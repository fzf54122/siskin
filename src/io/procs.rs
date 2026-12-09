// @Time    : 2026/11/13
// @Author  : fzf
// @FileName: procs.rs
// @Software: Siskin

//! 本机进程查询：从 PTY 会话的 shell pid 出发，按 `/proc` 的 ppid 关系
//! 收集子孙进程，认出正在跑的 Agent CLI。只读 `/proc`，不杀进程、不
//! 发信号；进程表是快照，读失败 / 解析异常的行按不可信输入跳过。
//!
//! 认不出的 CLI 不猜：只匹配 argv[0] basename 的已知名单。`npx claude`
//! 这类 argv[0] 是包装器的场景会漏报，但把 `ls claude` 误报成 Agent 更
//! 糟——状态必须真实（plan.md §6）。

use std::collections::HashMap;
use std::path::Path;

/// 已知 Agent CLI 名单：按可执行文件名（argv[0] basename）精确匹配，
/// 也认 `claude-2.0` 这类带后缀的版本化名字。
const AGENT_CLIS: &[&str] = &[
    "claude",
    "codex",
    "opencode",
    "gemini",
    "qwen",
    "aider",
    "goose",
    "crush",
    "cursor-agent",
    "copilot",
    "continue",
    "plandex",
    "amp",
    "droid",
];

/// 每个 PTY 根进程一问：树下有没有 Agent CLI 在跑，返回 `(根 pid, 名称)`。
/// 一棵树下命中多个时取进程表顺序里的第一个，名单名本身就是展示名。
pub(crate) fn agent_cli_names(roots: &[i32]) -> Vec<(i32, String)> {
    if roots.is_empty() {
        return Vec::new();
    }
    let children = child_map();
    let mut found: Vec<(i32, String)> = Vec::new();
    for &root in roots {
        let mut queue: Vec<i32> = vec![root];
        let mut seen: Vec<i32> = Vec::new();
        while let Some(pid) = queue.pop() {
            if pid < 1 || seen.contains(&pid) {
                continue;
            }
            seen.push(pid);
            if let Some(name) = agent_name(pid) {
                found.push((root, name));
                break;
            }
            if let Some(kids) = children.get(&pid) {
                queue.extend(kids.iter().copied());
            }
        }
    }
    found
}

/// `/proc` 全量扫一遍，建 `父 pid → 子 pid 列表` 的图。PID 复用不在这
/// 一层处理：调用方每轮按当前会话 pid 查表，陈旧条目自然失配。
fn child_map() -> HashMap<i32, Vec<i32>> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return HashMap::new();
    };
    let mut map: HashMap<i32, Vec<i32>> = HashMap::new();
    for entry in entries.flatten() {
        let Some(pid) = parse_pid(&entry.file_name()) else {
            continue;
        };
        let stat_path = format!("/proc/{pid}/stat");
        if let Some((_, ppid)) = ppid_of(&stat_path)
            && ppid > 0
        {
            map.entry(ppid).or_default().push(pid);
        }
    }
    map
}

/// 进程的父 pid。`comm` 字段可含空格与括号，解析从最后一个 `)` 之后
/// 开始：`pid (comm) state ppid …`。
fn ppid_of(path: &str) -> Option<(i32, i32)> {
    let text = std::fs::read_to_string(Path::new(path)).ok()?;
    let (pid, rest) = text.split_once(' ')?;
    let pid: i32 = pid.parse().ok()?;
    let close = rest.rfind(')')?;
    let fields: Vec<&str> = rest[close + 1..].split_whitespace().collect();
    let ppid: i32 = fields.get(1)?.parse().ok()?;
    Some((pid, ppid))
}

fn parse_pid(name: &std::ffi::OsStr) -> Option<i32> {
    name.to_string_lossy().parse().ok()
}

/// 这个进程是不是 Agent CLI：读 `cmdline` 的 argv[0]，取 basename 匹配
/// 名单。读不到（僵尸 / 权限）时 `None`，不猜。
fn agent_name(pid: i32) -> Option<String> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let argv0 = raw.split(|byte| *byte == 0).next()?;
    let argv0 = String::from_utf8_lossy(argv0);
    let base = Path::new(argv0.as_ref()).file_name()?.to_string_lossy();
    AGENT_CLIS
        .iter()
        .find(|cli| base == **cli || base.starts_with(&format!("{cli}-")))
        .map(|cli| (*cli).to_string())
}

/// 每个根进程树下处于 LISTEN 的 TCP 端口，返回 `(根 pid, 端口)`，无端口的根不返回。
/// 只读 `/proc/net/tcp{,6}` 与 `/proc/<pid>/fd`；读不到的进程跳过。
pub(crate) fn listening_ports(roots: &[i32]) -> Vec<(i32, Vec<u16>)> {
    if roots.is_empty() {
        return Vec::new();
    }
    let mut listen: HashMap<u64, u16> = HashMap::new();
    for path in ["/proc/net/tcp", "/proc/net/tcp6"] {
        if let Ok(text) = std::fs::read_to_string(path) {
            for (port, inode) in parse_listen(&text) {
                listen.insert(inode, port);
            }
        }
    }
    if listen.is_empty() {
        return Vec::new();
    }
    let children = child_map();
    roots
        .iter()
        .map(|&root| {
            let mut ports: Vec<u16> = Vec::new();
            let mut queue = vec![root];
            let mut seen: Vec<i32> = Vec::new();
            while let Some(pid) = queue.pop() {
                if pid < 1 || seen.contains(&pid) {
                    continue;
                }
                seen.push(pid);
                for inode in socket_inodes(pid) {
                    if let Some(&port) = listen.get(&inode)
                        && !ports.contains(&port)
                    {
                        ports.push(port);
                    }
                }
                if let Some(kids) = children.get(&pid) {
                    queue.extend(kids.iter().copied());
                }
            }
            ports.sort_unstable();
            (root, ports)
        })
        .filter(|(_, ports)| !ports.is_empty())
        .collect()
}

fn socket_inodes(pid: i32) -> Vec<u64> {
    let Ok(entries) = std::fs::read_dir(format!("/proc/{pid}/fd")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let target = std::fs::read_link(entry.path()).ok()?;
            let text = target.to_string_lossy();
            text.strip_prefix("socket:[")?
                .strip_suffix(']')?
                .parse()
                .ok()
        })
        .collect()
}

/// 解析 `/proc/net/tcp{,6}`：只取 `st == 0A`（LISTEN），返回 `(端口, inode)`。
fn parse_listen(text: &str) -> Vec<(u16, u64)> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.get(3) != Some(&"0A") {
                return None;
            }
            let port = u16::from_str_radix(fields.get(1)?.rsplit_once(':')?.1, 16).ok()?;
            let inode = fields.get(9)?.parse().ok()?;
            Some((port, inode))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn parses_listening_sockets_only() {
        let text = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 0100007F:1435 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 4242 1 0\n   1: 0100007F:9C40 0100007F:1435 01 00000000:00000000 00:00000000 00000000  1000        0 4343 1 0\n   2: 00000000000000000000000001000000:0019 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 34956 1 0\n";
        assert_eq!(parse_listen(text), vec![(5173, 4242), (25, 34956)]);
        assert!(parse_listen("").is_empty());
    }

    /// 本机 Linux 环境的最小闭环：`bash -c 'exec -a claude sleep 2'`
    /// 把 pid 原样替换成 argv[0]=claude 的 sleep，ppid 就是测试进程。
    #[test]
    fn detects_agent_cli_by_argv0_basename() {
        let mut child = Command::new("bash")
            .arg("-c")
            .arg("exec -a claude sleep 2")
            .spawn()
            .expect("测试进程应能启动");
        let pid = child.id() as i32;
        let found = agent_cli_names(&[pid]);
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, pid);
        assert_eq!(found[0].1, "claude");
    }

    /// argv[0] 是普通命令 / shell：不误报成 Agent。
    #[test]
    fn ignores_plain_commands() {
        let mut child = Command::new("sleep")
            .arg("2")
            .spawn()
            .expect("测试进程应能启动");
        let pid = child.id() as i32;
        let found = agent_cli_names(&[pid]);
        let _ = child.kill();
        let _ = child.wait();
        assert!(found.is_empty(), "sleep 不是 Agent CLI，不应命中");
    }

    /// 单条 /proc 数据的解析：comm 含空格与括号时仍要拿到 ppid。
    #[test]
    fn parses_stat_line_with_tricky_comm() {
        let text = "4242 (we ird) (name) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2";
        let (pid, ppid) = ppid_of_text(text).expect("坏行之外的正常行应能解析");
        assert_eq!(pid, 4242);
        assert_eq!(ppid, 1);
    }

    /// 坏行（无括号 / pid 非数字）按不可信输入跳过。
    #[test]
    fn skips_malformed_stat_lines() {
        assert!(ppid_of_text("nonsense").is_none());
        assert!(ppid_of_text("1 () S x 1").is_none());
    }

    fn ppid_of_text(text: &str) -> Option<(i32, i32)> {
        let (pid, rest) = text.split_once(' ')?;
        let pid: i32 = pid.parse().ok()?;
        let close = rest.rfind(')')?;
        let fields: Vec<&str> = rest[close + 1..].split_whitespace().collect();
        let ppid: i32 = fields.get(1)?.parse().ok()?;
        Some((pid, ppid))
    }
}
