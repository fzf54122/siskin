// @Time    : 2026/12/9 04:35
// @Author  : fzf
// @FileName: gh.rs
// @Software: Siskin

//! 只读 GitHub CLI 采集：在会话目录跑 `gh pr view --json`。未安装、未登录、
//! 当前分支没有 PR 或任何失败都返回 `None`，调用方据此不显示 PR 卡片。

use std::path::Path;
use std::process::{Command, Stdio};

/// stdout 上限：PR 摘要只有几百字节，超出视为异常输出丢弃。
const MAX_OUTPUT_BYTES: usize = 64 * 1024;

pub(crate) fn pr_view(dir: &Path) -> Option<String> {
    let output = Command::new("gh")
        .args(["pr", "view", "--json", "number,title,state,url,isDraft"])
        .current_dir(dir)
        .env("GH_PROMPT_DISABLED", "1")
        .env("NO_COLOR", "1")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() || output.stdout.len() > MAX_OUTPUT_BYTES {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}
