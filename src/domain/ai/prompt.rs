// @Time    : 2026/12/10 18:00
// @Author  : fzf
// @FileName: prompt.rs
// @Software: Siskin

//! 三种功能的提示词拼装。顺序固定为「先打码、再截断」：截断不会把
//! 半截密钥漏出去。用户消息超过 8 KiB 时只留末尾（问题与输出尾部在后面）。

use super::redact::redact;

pub(crate) const MAX_INPUT_BYTES: usize = 8 * 1024;
pub(crate) const MAX_OUTPUT_LINES: usize = 200;
const TRUNCATED_NOTE: &str = "[内容过长，已截断，仅保留末尾 8 KiB]\n";

const ASK_SYSTEM: &str = "你是 Linux 终端助手。根据用户描述，给出一条可在其 Shell 中直接运行的命令，\
放在一个代码块里，代码块后用一句中文说明。只给一条命令，不要多行脚本。";
const EXPLAIN_SYSTEM: &str = "你是 Linux 终端助手。用中文简要说明下面这条命令失败的原因，\
再给出修复建议；建议里的命令放在代码块里。";
const SELECTION_SYSTEM: &str =
    "你是 Linux 终端助手。用户引用了一段终端输出并提出问题，用中文简要回答。";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    System,
    User,
}

impl Role {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ChatMessage {
    pub role: Role,
    pub content: String,
}

/// 只发路径名与名称，不发目录内容。
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShellContext<'a> {
    pub shell: &'a str,
    pub cwd: &'a str,
    pub os: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Prompt {
    pub messages: Vec<ChatMessage>,
    pub redactions: usize,
    pub truncated: bool,
}

impl Prompt {
    /// 发送预览：与请求体里的消息逐字一致。
    pub(crate) fn preview(&self) -> String {
        self.messages
            .iter()
            .map(|m| format!("[{}]\n{}", m.role.as_str(), m.content))
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

pub(crate) fn ask_command(ctx: ShellContext, request: &str) -> Prompt {
    build(ASK_SYSTEM, format!("{}需求：{request}", context_block(ctx)))
}

pub(crate) fn explain_failure(
    ctx: ShellContext,
    command: &str,
    exit_code: Option<i32>,
    output: &str,
) -> Prompt {
    let code = exit_code.map_or_else(|| "未知".to_string(), |code| code.to_string());
    let tail = tail_lines(output, MAX_OUTPUT_LINES);
    let user = format!(
        "{}命令：{command}\n退出码：{code}\n输出末尾：\n{tail}",
        context_block(ctx)
    );
    build(EXPLAIN_SYSTEM, user)
}

pub(crate) fn ask_selection(ctx: ShellContext, selection: &str, question: &str) -> Prompt {
    let user = format!(
        "{}引用的终端输出：\n{selection}\n\n问题：{question}",
        context_block(ctx)
    );
    build(SELECTION_SYSTEM, user)
}

fn context_block(ctx: ShellContext) -> String {
    format!(
        "Shell：{}\n工作目录：{}\n系统：{}\n",
        ctx.shell, ctx.cwd, ctx.os
    )
}

fn build(system: &str, user: String) -> Prompt {
    let redacted = redact(&user);
    let (content, truncated) = truncate_tail(&redacted.text);
    Prompt {
        messages: vec![
            ChatMessage {
                role: Role::System,
                content: system.to_string(),
            },
            ChatMessage {
                role: Role::User,
                content,
            },
        ],
        redactions: redacted.count,
        truncated,
    }
}

fn truncate_tail(s: &str) -> (String, bool) {
    if s.len() <= MAX_INPUT_BYTES {
        return (s.to_string(), false);
    }
    let mut start = s.len() - MAX_INPUT_BYTES;
    while !s.is_char_boundary(start) {
        start += 1;
    }
    (format!("{TRUNCATED_NOTE}{}", &s[start..]), true)
}

fn tail_lines(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTX: ShellContext = ShellContext {
        shell: "zsh",
        cwd: "/home/fzf",
        os: "Deepin 20.9",
    };

    fn user(prompt: &Prompt) -> &str {
        &prompt.messages[1].content
    }

    #[test]
    fn ask_command_carries_context_and_request() {
        let prompt = ask_command(CTX, "找出大于 100M 的文件");
        assert_eq!(prompt.messages[0].role, Role::System);
        assert!(user(&prompt).contains("Shell：zsh"));
        assert!(user(&prompt).contains("工作目录：/home/fzf"));
        assert!(user(&prompt).ends_with("需求：找出大于 100M 的文件"));
        assert!(!prompt.truncated);
    }

    #[test]
    fn explain_failure_keeps_only_the_last_lines() {
        let output: String = (0..300).map(|i| format!("line {i}\n")).collect();
        let prompt = explain_failure(CTX, "make", Some(2), &output);
        assert!(user(&prompt).contains("退出码：2"));
        assert!(user(&prompt).contains("line 299"));
        assert!(user(&prompt).contains("line 100"));
        assert!(!user(&prompt).contains("line 99\n"));
    }

    #[test]
    fn unknown_exit_code_is_spelled_out() {
        let prompt = explain_failure(CTX, "x", None, "");
        assert!(user(&prompt).contains("退出码：未知"));
    }

    #[test]
    fn secrets_are_redacted_before_sending() {
        let prompt = ask_selection(CTX, "export OPENAI=sk-abcdefghijklmnop1234", "这是什么");
        assert!(!user(&prompt).contains("abcdefghijklmnop"));
        assert_eq!(prompt.redactions, 1);
        assert!(prompt.preview().contains("sk-[REDACTED]"));
    }

    #[test]
    fn long_selection_is_truncated_and_noted() {
        let selection = "中".repeat(MAX_INPUT_BYTES);
        let prompt = ask_selection(CTX, &selection, "总结一下");
        assert!(prompt.truncated);
        assert!(user(&prompt).starts_with(TRUNCATED_NOTE));
        assert!(user(&prompt).ends_with("问题：总结一下"));
        assert!(user(&prompt).len() <= MAX_INPUT_BYTES + TRUNCATED_NOTE.len());
    }

    #[test]
    fn preview_matches_messages() {
        let prompt = ask_command(CTX, "ls");
        let preview = prompt.preview();
        assert!(preview.starts_with("[system]\n"));
        assert!(preview.contains(&format!("[user]\n{}", user(&prompt))));
    }
}
