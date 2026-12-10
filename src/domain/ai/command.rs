// @Time    : 2026/12/10 18:00
// @Author  : fzf
// @FileName: command.rs
// @Software: Siskin

//! 从模型回复里取出单条命令。结果只会被填进输入行，所以宁可拒绝：
//! 多行或含控制字符（含换行、回车、ESC）一律不填，避免「填入即执行」。

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CommandError {
    Empty,
    MultiLine,
    ControlChar,
}

impl CommandError {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::Empty => "回复里没有命令。",
            Self::MultiLine => "回复是多行脚本，只支持填入单条命令。",
            Self::ControlChar => "回复含控制字符，已拒绝填入。",
        }
    }
}

pub(crate) fn extract_command(reply: &str) -> Result<String, CommandError> {
    let body = fenced_body(reply).unwrap_or(reply).trim();
    let line = body.strip_prefix("$ ").unwrap_or(body).trim();
    if line.is_empty() {
        Err(CommandError::Empty)
    } else if line.contains(['\n', '\r']) {
        Err(CommandError::MultiLine)
    } else if line.chars().any(char::is_control) {
        Err(CommandError::ControlChar)
    } else {
        Ok(line.to_string())
    }
}

/// 第一个代码围栏的内容；跳过语言标记行，没有闭合围栏时取到末尾。
fn fenced_body(reply: &str) -> Option<&str> {
    let open = reply.find("```")?;
    let after = &reply[open + 3..];
    let newline = after.find('\n');
    if let Some(close) = after.find("```")
        && newline.is_none_or(|n| n > close)
    {
        // 行内围栏：```ls -la```
        return Some(&after[..close]);
    }
    let body = &after[newline.map_or(after.len(), |n| n + 1)..];
    Some(body.find("```").map_or(body, |close| &body[..close]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_reply_is_taken_as_is() {
        assert_eq!(extract_command("  ls -la \n").as_deref(), Ok("ls -la"));
    }

    #[test]
    fn fenced_block_with_language_tag() {
        let reply = "可以这样：\n```bash\nfind . -size +100M\n```\n列出大于 100M 的文件。";
        assert_eq!(extract_command(reply).as_deref(), Ok("find . -size +100M"));
    }

    #[test]
    fn inline_and_unclosed_fences() {
        assert_eq!(extract_command("```du -sh```").as_deref(), Ok("du -sh"));
        assert_eq!(extract_command("```sh\ndf -h").as_deref(), Ok("df -h"));
    }

    #[test]
    fn prompt_sign_is_stripped() {
        assert_eq!(
            extract_command("```\n$ git status\n```").as_deref(),
            Ok("git status")
        );
    }

    #[test]
    fn multi_line_is_rejected() {
        let reply = "```bash\ncd /tmp\nrm -rf x\n```";
        assert_eq!(extract_command(reply), Err(CommandError::MultiLine));
        assert_eq!(extract_command("ls\r\nrm x"), Err(CommandError::MultiLine));
    }

    #[test]
    fn control_chars_are_rejected() {
        assert_eq!(
            extract_command("echo \u{1b}[31m"),
            Err(CommandError::ControlChar)
        );
        assert_eq!(extract_command("ls\tx"), Err(CommandError::ControlChar));
    }

    #[test]
    fn empty_reply_is_rejected() {
        assert_eq!(extract_command("  "), Err(CommandError::Empty));
        assert_eq!(extract_command("```bash\n```"), Err(CommandError::Empty));
    }
}
