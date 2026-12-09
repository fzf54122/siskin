// @Time    : 2026/11/13
// @Author  : fzf
// @FileName: git.rs
// @Software: Siskin

//! 只读 git 采集：在指定目录跑 `git status` / `git diff`，把原始输出
//! 交给 domain 解析。不写仓库、不开 pager；stdout 有字节上限，读满即
//! 杀进程，防止巨型 diff 拖住后台线程。stderr 在 stdout 读完后才收，
//! 这些命令的 stderr 只在结束时写一两行，不会塞满管道卡住 stdout 读。

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};

/// 单次采集的输出上限（字节）。`parse_diff` 另有行数上限。
const MAX_OUTPUT_BYTES: usize = 256 * 1024;

/// 一次采集的结果。`NotRepo` 表示目录不是 Git 仓库（正常态），
/// `Text` 是原始输出，`Failed` 是 git 报错或无法运行。
pub(crate) enum GitOutput {
    NotRepo,
    Text(String),
    Failed(String),
}

/// 读取仓库状态。任何写操作都不做；`GIT_OPTIONAL_LOCKS=0` 避免 git
/// 后台刷新索引文件。
pub(crate) fn status(dir: &Path) -> Result<GitOutput, String> {
    run(dir, &["status", "--porcelain=v1", "-z", "--branch"])
}

/// 选中文件的 diff：`staged` 用 `--cached`（暂存区 vs HEAD），否则是
/// 工作区 vs 暂存区。未跟踪文件没有 diff，调用方不发这个请求。
pub(crate) fn diff(dir: &Path, path: &str, staged: bool) -> Result<GitOutput, String> {
    let mut args = vec!["diff", "--no-color"];
    if staged {
        args.push("--cached");
    }
    args.push("--");
    args.push(path);
    run(dir, &args)
}

/// 工作区 + 暂存区相对 HEAD 的增删行统计；未跟踪文件不计入。
pub(crate) fn numstat(dir: &Path) -> Result<GitOutput, String> {
    run(dir, &["diff", "--no-color", "--numstat", "HEAD"])
}

fn run(dir: &Path, args: &[&str]) -> Result<GitOutput, String> {
    let mut child = spawn(dir, args)?;
    let text = read_capped(&mut child)?;
    let truncated = text.len() >= MAX_OUTPUT_BYTES;
    if truncated {
        // 管道读满：git 还在写，先杀掉，wait 才不会等它自然退出。
        let _ = child.kill();
    }
    let stderr_handle = child.stderr.take();
    let code = child
        .wait()
        .map_err(|error| format!("git 进程异常：{error}"))?
        .success();
    let message = drain(stderr_handle);
    if !truncated && !code {
        return Ok(classify_failure(&message));
    }
    let mut out = String::from_utf8_lossy(&text).into_owned();
    if truncated {
        out.push_str("\n… 输出过长已截断");
    }
    Ok(GitOutput::Text(out))
}

fn spawn(dir: &Path, args: &[&str]) -> Result<Child, String> {
    Command::new("git")
        .arg("-c")
        .arg("core.quotePath=false")
        .arg("--no-pager")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        // 锁定消息语言：stderr 要按内容分类（是否在仓库里），不能随
        // 用户 locale 变。
        .env("LC_ALL", "C")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("无法运行 git：{error}"))
}

/// 读 stdout 到上限为止；超限的输出留在管道里，由 `kill` 收场。
fn read_capped(child: &mut Child) -> Result<Vec<u8>, String> {
    let Some(mut stdout) = child.stdout.take() else {
        return Err("git stdout 不可读".to_string());
    };
    let mut text = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        match stdout.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                let room = MAX_OUTPUT_BYTES.saturating_sub(text.len());
                text.extend_from_slice(&buffer[..read.min(room)]);
                if text.len() >= MAX_OUTPUT_BYTES {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    Ok(text)
}

/// 收掉 stderr 句柄的剩余内容（进程已 wait，不会阻塞在死管道上）。
fn drain(stderr: Option<std::process::ChildStderr>) -> String {
    let Some(mut stderr) = stderr else {
        return String::new();
    };
    let mut message = Vec::new();
    let _ = stderr.read_to_end(&mut message);
    String::from_utf8_lossy(&message).into_owned()
}

/// 退出码非 0：目录不在仓库里是正常态，其余取 stderr 首行给面板提示。
fn classify_failure(message: &str) -> GitOutput {
    if message.contains("not a git repository") || message.contains("不是 Git 仓库") {
        GitOutput::NotRepo
    } else {
        let line = message.lines().next().unwrap_or("git 退出码非 0");
        GitOutput::Failed(line.to_string())
    }
}
