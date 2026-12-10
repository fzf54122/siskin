// @Time    : 2026/12/10 18:10
// @Author  : fzf
// @FileName: client.rs
// @Software: Siskin

//! OpenAI 兼容的 Chat Completions 客户端（非流式）。调用方负责在后台线程执行。

use std::io::Read;
use std::time::Duration;

use crate::domain::ai::prompt::Prompt;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const GLOBAL_TIMEOUT: Duration = Duration::from_secs(60);
/// 响应体上限。`into_with_config()` 默认不限大小，必须显式设置。
const MAX_BODY_BYTES: u64 = 1024 * 1024;
/// 错误体只保留开头一段，避免把整页 HTML 塞进提示。
const MAX_ERROR_SNIPPET: usize = 300;

#[derive(Clone, Debug)]
pub(crate) struct Endpoint {
    /// 例如 `https://api.openai.com/v1/chat/completions`。
    pub(crate) url: String,
    pub(crate) model: String,
}

#[derive(Debug)]
pub(crate) enum AiError {
    Unreachable(String),
    Timeout,
    Status(u16, String),
    TooLarge,
    Format(String),
    Other(String),
}

impl std::fmt::Display for AiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AiError::Unreachable(detail) => write!(formatter, "无法连接 AI 服务：{detail}"),
            AiError::Timeout => write!(formatter, "AI 服务响应超时"),
            AiError::Status(code, body) if body.is_empty() => {
                write!(formatter, "AI 服务返回 HTTP {code}")
            }
            AiError::Status(code, body) => write!(formatter, "AI 服务返回 HTTP {code}：{body}"),
            AiError::TooLarge => write!(formatter, "AI 服务响应过大，已中止读取"),
            AiError::Format(detail) => write!(formatter, "无法解析 AI 服务响应：{detail}"),
            AiError::Other(detail) => write!(formatter, "AI 请求失败：{detail}"),
        }
    }
}

impl std::error::Error for AiError {}

impl From<ureq::Error> for AiError {
    fn from(error: ureq::Error) -> Self {
        use ureq::Timeout;
        match error {
            ureq::Error::Timeout(Timeout::Connect | Timeout::Resolve) => {
                AiError::Unreachable("连接超时".into())
            }
            ureq::Error::Timeout(_) | ureq::Error::BodyStalled => AiError::Timeout,
            ureq::Error::HostNotFound => AiError::Unreachable("找不到主机".into()),
            ureq::Error::ConnectionFailed => AiError::Unreachable("连接被拒绝".into()),
            ureq::Error::BodyExceedsLimit(_) => AiError::TooLarge,
            ureq::Error::StatusCode(code) => AiError::Status(code, String::new()),
            other => AiError::Other(other.to_string()),
        }
    }
}

pub(crate) struct Client {
    agent: ureq::Agent,
    endpoint: Endpoint,
    key: String,
}

impl Client {
    pub(crate) fn new(endpoint: Endpoint, key: String) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_global(Some(GLOBAL_TIMEOUT))
            .http_status_as_error(false)
            .build();
        Self {
            agent: ureq::Agent::new_with_config(config),
            endpoint,
            key,
        }
    }

    pub(crate) fn complete(&self, prompt: &Prompt) -> Result<String, AiError> {
        let body = request_body(&self.endpoint.model, prompt);
        let response = self
            .agent
            .post(&self.endpoint.url)
            .header("Authorization", format!("Bearer {}", self.key))
            .content_type("application/json")
            .send(body)?;
        let status = response.status().as_u16();
        let mut text = String::new();
        response
            .into_body()
            .into_with_config()
            .limit(MAX_BODY_BYTES)
            .reader()
            .read_to_string(&mut text)
            .map_err(map_read_error)?;
        if !(200..300).contains(&status) {
            return Err(AiError::Status(status, error_snippet(&text)));
        }
        parse_reply(&text)
    }
}

fn map_read_error(error: std::io::Error) -> AiError {
    if error.kind() == std::io::ErrorKind::TimedOut {
        return AiError::Timeout;
    }
    match error
        .into_inner()
        .map(|inner| inner.downcast::<ureq::Error>())
    {
        Some(Ok(inner)) => (*inner).into(),
        Some(Err(inner)) => AiError::Other(inner.to_string()),
        None => AiError::Other("读取响应失败".into()),
    }
}

fn request_body(model: &str, prompt: &Prompt) -> Vec<u8> {
    let messages: Vec<_> = prompt
        .messages
        .iter()
        .map(|m| serde_json::json!({ "role": m.role.as_str(), "content": m.content }))
        .collect();
    serde_json::json!({ "model": model, "messages": messages, "stream": false })
        .to_string()
        .into_bytes()
}

fn parse_reply(text: &str) -> Result<String, AiError> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| AiError::Format(error.to_string()))?;
    value
        .pointer("/choices/0/message/content")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| AiError::Format("缺少 choices[0].message.content".into()))
}

/// 优先取 OpenAI 风格的 `error.message`，否则截取原文开头。
fn error_snippet(text: &str) -> String {
    let message = serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|v| v.pointer("/error/message")?.as_str().map(str::to_string))
        .unwrap_or_else(|| text.trim().to_string());
    message.chars().take(MAX_ERROR_SNIPPET).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ai::prompt::{ShellContext, ask_command};

    const CTX: ShellContext = ShellContext {
        shell: "zsh",
        cwd: "/tmp",
        os: "Linux",
    };

    #[test]
    fn body_carries_model_and_roles() {
        let body = request_body("gpt-x", &ask_command(CTX, "ls"));
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["model"], "gpt-x");
        assert_eq!(value["stream"], false);
        assert_eq!(value["messages"][0]["role"], "system");
        assert_eq!(value["messages"][1]["role"], "user");
    }

    #[test]
    fn reply_content_is_extracted() {
        let text = r#"{"choices":[{"message":{"role":"assistant","content":"ls -la"}}]}"#;
        assert_eq!(parse_reply(text).unwrap(), "ls -la");
    }

    #[test]
    fn malformed_reply_is_format_error() {
        assert!(matches!(parse_reply("{}"), Err(AiError::Format(_))));
        assert!(matches!(parse_reply("<html>"), Err(AiError::Format(_))));
    }

    #[test]
    fn error_snippet_prefers_api_message_and_truncates() {
        let json = r#"{"error":{"message":"Incorrect API key"}}"#;
        assert_eq!(error_snippet(json), "Incorrect API key");
        let long = "错".repeat(1000);
        assert_eq!(error_snippet(&long).chars().count(), MAX_ERROR_SNIPPET);
    }

    #[test]
    fn ureq_errors_map_to_user_categories() {
        assert!(matches!(
            AiError::from(ureq::Error::Timeout(ureq::Timeout::Connect)),
            AiError::Unreachable(_)
        ));
        assert!(matches!(
            AiError::from(ureq::Error::Timeout(ureq::Timeout::Global)),
            AiError::Timeout
        ));
        assert!(matches!(
            AiError::from(ureq::Error::BodyExceedsLimit(1)),
            AiError::TooLarge
        ));
        assert!(matches!(
            AiError::from(ureq::Error::HostNotFound),
            AiError::Unreachable(_)
        ));
    }
}
