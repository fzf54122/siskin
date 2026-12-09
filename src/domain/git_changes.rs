// @Time    : 2026/11/13
// @Author  : fzf
// @FileName: git_changes.rs
// @Software: Siskin

//! Git 变更视图的纯数据与解析：porcelain 状态解析、unified diff 行分类、
//! 视图缓存。不碰进程与 GPUI；`git` 的输出按不可信输入处理，坏行跳过、
//! 超长截断，不让巨型 diff 拖垮面板。

use std::time::{Duration, Instant};

/// 状态刷新节流：Changes 页打开时 render 每帧都到，最多 1s 发起一次
/// 后台 `git status`；选中文件的 diff 拉取由点击与状态变化触发，不走它。
pub(crate) const GIT_REFRESH_INTERVAL: Duration = Duration::from_millis(1000);

/// 渲染行数上限：超过就截断并附一行说明，防止巨型 diff 把面板变成
/// 几万行文本的渲染负担。
pub(crate) const MAX_DIFF_LINES: usize = 2000;

/// porcelain XY 状态里的单列状态。`X` 是暂存区相对 HEAD，`Y` 是工作区
/// 相对暂存区；`?` 只在 `Y` 列有意义（未跟踪文件没有暂存概念）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GitFileStatus {
    Modified,
    Added,
    Deleted,
    Renamed,
    Copied,
    TypeChange,
    Untracked,
    Conflict,
}

impl GitFileStatus {
    pub(crate) fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            b'M' => Self::Modified,
            b'A' => Self::Added,
            b'D' => Self::Deleted,
            b'R' => Self::Renamed,
            b'C' => Self::Copied,
            b'T' => Self::TypeChange,
            b'?' => Self::Untracked,
            b'U' => Self::Conflict,
            _ => return None,
        })
    }

    /// 列表徽章上的标记。
    pub(crate) fn badge(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Added => "A",
            Self::Deleted => "D",
            Self::Renamed => "R",
            Self::Copied => "C",
            Self::TypeChange => "T",
            Self::Untracked => "??",
            Self::Conflict => "U",
        }
    }
}

/// 一条变更：工作区里的一个路径，带暂存 / 未暂存两列状态。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GitChange {
    pub path: String,
    /// 重命名 / 复制时的原始路径（porcelain 的第二个 NUL 字段）。
    pub orig_path: Option<String>,
    pub staged: Option<GitFileStatus>,
    pub unstaged: Option<GitFileStatus>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GitStatus {
    pub branch: String,
    pub changes: Vec<GitChange>,
}

/// 选中要阅读 diff 的文件。`staged` 决定取「暂存区 vs HEAD」还是
/// 「工作区 vs 暂存区」；`untracked` 文件没有 diff，直接给提示。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GitSelection {
    pub path: String,
    pub staged: bool,
    pub untracked: bool,
}

/// 采集失败的原因。`NotRepo` 是正常态（目录不在仓库里），`Message`
/// 是 git 报错或无法运行，都只影响展示，不影响终端本身。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum GitViewError {
    NotRepo,
    Message(String),
}

/// unified diff 的一行分类。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DiffLineKind {
    Meta,
    Hunk,
    Add,
    Del,
    Context,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiffLine {
    pub kind: DiffLineKind,
    pub text: String,
}

/// Changes 页缓存：状态列表 + 选中文件的 diff。`dirty_*` 置位时下一帧
/// 发起后台刷新；`pending_*` 表示对应后台任务在跑，期间不再重复发起。
/// `dir` 记录上次采集的目录，切到别的仓库时强制立即重算。
#[derive(Debug)]
pub(crate) struct GitView {
    pub status: Option<GitStatus>,
    pub error: Option<GitViewError>,
    pub selected: Option<GitSelection>,
    pub diff: Option<Vec<DiffLine>>,
    pub dir: Option<std::path::PathBuf>,
    pub refreshed: Instant,
    pub dirty: bool,
    pub pending_status: bool,
    pub diff_dirty: bool,
    pub pending_diff: bool,
}

impl Default for GitView {
    fn default() -> Self {
        Self {
            status: None,
            error: None,
            selected: None,
            diff: None,
            dir: None,
            refreshed: Instant::now(),
            dirty: true,
            pending_status: false,
            diff_dirty: false,
            pending_diff: false,
        }
    }
}

/// 解析 `git status --porcelain=v1 -z --branch` 输出。`-z` 用 NUL 分隔，
/// 条目是 `XY` + 空格 + 路径；重命名 / 复制条目后面跟着原始路径字段。
/// 首字段是 `## branch` 元信息。坏行按不可信输入直接跳过。
pub(crate) fn parse_status(raw: &str) -> GitStatus {
    let mut status = GitStatus::default();
    let mut fields = raw.split('\0').filter(|field| !field.is_empty());
    let Some(head) = fields.next() else {
        return status;
    };
    if let Some(branch) = head.strip_prefix("## ") {
        status.branch = branch_label(branch);
    }
    let mut rename = None;
    for field in fields {
        if let Some(change) = parse_entry(field) {
            if is_rename(&change) {
                rename = Some(change);
            } else {
                status.changes.push(change);
            }
        } else if let Some(mut change) = rename.take() {
            change.orig_path = Some(field.to_string());
            status.changes.push(change);
        }
    }
    status
}

fn parse_entry(field: &str) -> Option<GitChange> {
    let bytes = field.as_bytes();
    if bytes.len() < 3 || bytes[2] != b' ' {
        return None;
    }
    let staged = staged_status(bytes[0]);
    let unstaged = unstaged_status(bytes[1]);
    let path = &field[3..];
    if staged.is_none() && unstaged.is_none() {
        return None;
    }
    Some(GitChange {
        path: path.to_string(),
        orig_path: None,
        staged,
        unstaged,
    })
}

fn staged_status(code: u8) -> Option<GitFileStatus> {
    match code {
        b' ' | b'?' | b'!' => None,
        b'U' => Some(GitFileStatus::Conflict),
        other => GitFileStatus::from_code(other),
    }
}

fn unstaged_status(code: u8) -> Option<GitFileStatus> {
    match code {
        b' ' | b'!' => None,
        b'?' => Some(GitFileStatus::Untracked),
        b'U' => Some(GitFileStatus::Conflict),
        other => GitFileStatus::from_code(other),
    }
}

fn is_rename(change: &GitChange) -> bool {
    matches!(
        change.staged,
        Some(GitFileStatus::Renamed | GitFileStatus::Copied)
    ) || matches!(
        change.unstaged,
        Some(GitFileStatus::Renamed | GitFileStatus::Copied)
    )
}

/// `## main...origin/main [ahead 1]` → `main`；空仓库的
/// `## No commits yet on main` 转成中文说明。分离头指针原样展示。
fn branch_label(branch: &str) -> String {
    let branch = branch.split("...").next().unwrap_or(branch);
    let branch = branch.split(" [").next().unwrap_or(branch);
    match branch.strip_prefix("No commits yet on ") {
        Some(name) => format!("{name} · 暂无提交"),
        None => branch.to_string(),
    }
}

/// 把 `git diff` 输出按行分类。输入不可信：只看行前缀分类，内容原样
/// 展示，超出行数上限就截断并附说明。
pub(crate) fn parse_diff(raw: &str) -> Vec<DiffLine> {
    let taken: Vec<&str> = raw.lines().take(MAX_DIFF_LINES + 1).collect();
    let overflow = taken.len() > MAX_DIFF_LINES;
    let count = if overflow {
        MAX_DIFF_LINES - 1
    } else {
        taken.len()
    };
    let mut lines: Vec<DiffLine> = taken[..count]
        .iter()
        .map(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            DiffLine {
                kind: classify(line),
                text: line.to_string(),
            }
        })
        .collect();
    if overflow {
        lines.push(DiffLine {
            kind: DiffLineKind::Meta,
            text: "… diff 过长，已截断".to_string(),
        });
    }
    lines
}

fn classify(line: &str) -> DiffLineKind {
    if line.starts_with("diff ")
        || line.starts_with("index ")
        || line.starts_with("---")
        || line.starts_with("+++")
        || line.starts_with("old ")
        || line.starts_with("new ")
        || line.starts_with("rename ")
        || line.starts_with("similarity ")
        || line.starts_with("copy ")
        || line.starts_with("Binary files")
        || line.starts_with("\\ ")
    {
        DiffLineKind::Meta
    } else if line.starts_with("@@") {
        DiffLineKind::Hunk
    } else if line.starts_with('+') {
        DiffLineKind::Add
    } else if line.starts_with('-') {
        DiffLineKind::Del
    } else {
        DiffLineKind::Context
    }
}

/// 解析 `git diff --numstat` 输出：返回（文件数, 新增行, 删除行）。
/// 二进制文件的计数是 `-`，只计文件数。
pub(crate) fn parse_numstat(raw: &str) -> (usize, usize, usize) {
    let mut total = (0, 0, 0);
    for line in raw.lines() {
        let mut fields = line.split_whitespace();
        let (Some(added), Some(deleted), Some(_)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        total.0 += 1;
        total.1 += added.parse::<usize>().unwrap_or(0);
        total.2 += deleted.parse::<usize>().unwrap_or(0);
    }
    total
}

#[cfg(test)]
mod numstat_tests {
    use super::parse_numstat;

    #[test]
    fn sums_lines_and_counts_binary_files() {
        let raw = "10 2 src/a.rs\n-  -  logo.png\n3 0 README.md\n";
        assert_eq!(parse_numstat(raw), (3, 13, 2));
        assert_eq!(parse_numstat(""), (0, 0, 0));
    }
}
