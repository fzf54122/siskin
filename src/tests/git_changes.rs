// @Time    : 2026/11/13
// @Author  : fzf
// @FileName: git_changes.rs
// @Software: Siskin

//! Git 变更页：porcelain / diff 解析、io 采集（真实临时仓库）、
//! 渲染与选中交互。git 二进制缺失时 io 级用例自行跳过。

use std::path::{Path, PathBuf};
use std::process::Command;

use gpui::{AppContext as _, TestAppContext};

use super::views::{click, redraw, window};
use crate::app::{AgentPanelTab, SiskinApp};
use crate::domain::git_changes::{
    DiffLineKind, GitFileStatus, GitSelection, GitViewError, parse_diff, parse_status,
};
use crate::io::git::{self, GitOutput};

fn leak_selector(selector: &str) -> &'static str {
    Box::leak(selector.to_string().into_boxed_str())
}

/// git 不在的环境（最小 CI）不跑真实采集用例：跳过而不是失败，
/// 与 tmux 缺失的处理保持一致的可控策略。
fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

fn git_in(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .is_ok_and(|output| output.status.success())
}

/// 一个提交过的最小仓库，`main` 起名失败就退回 git 默认分支。
fn temp_repo() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("临时目录应该能建");
    let root = dir.path().to_path_buf();
    if !git_in(&root, &["init", "-b", "main"]) {
        git_in(&root, &["init"]);
    }
    git_in(&root, &["config", "user.email", "test@siskin.local"]);
    git_in(&root, &["config", "user.name", "Siskin Test"]);
    (dir, root)
}

// ---- porcelain 解析 ----

#[test]
fn parse_status_reads_branch_and_columns() {
    // 用 concat! 保留行首空格：porcelain 的 XY 列对空格敏感，字符串
    // 续行的 `\` 会吞掉下一行的行首空白，语义就变了。
    let raw = concat!(
        "## main...origin/main [ahead 1]\0",
        "M  src/ui/mod.rs\0",
        " M src/app/keys.rs\0",
        "A  Cargo.toml\0",
        "?? docs/notes.md\0",
        "UU conflict.rs\0",
    );
    let status = parse_status(raw);
    assert_eq!(status.branch, "main");
    assert_eq!(status.changes.len(), 5);
    let first = &status.changes[0];
    assert_eq!(first.path, "src/ui/mod.rs");
    assert_eq!(first.staged, Some(GitFileStatus::Modified));
    assert_eq!(first.unstaged, None);
    let second = &status.changes[1];
    assert_eq!(second.staged, None);
    assert_eq!(second.unstaged, Some(GitFileStatus::Modified));
    let untracked = &status.changes[3];
    assert_eq!(untracked.staged, None);
    assert_eq!(untracked.unstaged, Some(GitFileStatus::Untracked));
    let conflict = &status.changes[4];
    assert_eq!(conflict.unstaged, Some(GitFileStatus::Conflict));
}

#[test]
fn parse_status_pairs_renamed_paths() {
    let status = parse_status("## main\0R  new.rs\0old.rs\0");
    assert_eq!(status.changes.len(), 1);
    let change = &status.changes[0];
    assert_eq!(change.path, "new.rs");
    assert_eq!(change.orig_path.as_deref(), Some("old.rs"));
    assert_eq!(change.staged, Some(GitFileStatus::Renamed));
}

#[test]
fn parse_status_skips_untrusted_lines_and_keeps_branch() {
    // 分支元信息必须是第一个字段；其余坏行按不可信输入跳过。
    let status = parse_status("## main\0junk\0ZZ bad\0x\0");
    assert_eq!(status.branch, "main");
    assert!(status.changes.is_empty());
}

#[test]
fn parse_status_translates_no_commits_branch() {
    let status = parse_status("## No commits yet on main\0");
    assert_eq!(status.branch, "main · 暂无提交");
}

// ---- diff 解析 ----

#[test]
fn parse_diff_classifies_lines() {
    let diff = parse_diff(concat!(
        "diff --git a/a.rs b/a.rs\n",
        "index 111..222 100644\n",
        "--- a/a.rs\n",
        "+++ b/a.rs\n",
        "@@ -1,3 +1,3 @@\n",
        " fn a() {}\n",
        "-let b = 1;\n",
        "+let b = 2;\n",
    ));
    assert_eq!(diff[0].kind, DiffLineKind::Meta);
    assert_eq!(diff[4].kind, DiffLineKind::Hunk);
    assert_eq!(diff[5].kind, DiffLineKind::Context);
    assert_eq!(diff[6].kind, DiffLineKind::Del);
    assert_eq!(diff[7].kind, DiffLineKind::Add);
    assert_eq!(diff[7].text, "+let b = 2;");
}

#[test]
fn parse_diff_caps_huge_output() {
    let raw = "+a\n".repeat(3000);
    let diff = parse_diff(&raw);
    assert_eq!(diff.len(), 2000);
    assert_eq!(diff[1999].kind, DiffLineKind::Meta);
    assert_eq!(diff[1999].text, "… diff 过长，已截断");
}

// ---- io 采集（真实仓库） ----

#[test]
fn git_status_reads_real_repo() {
    if !git_available() {
        return;
    }
    let (_dir, root) = temp_repo();
    std::fs::write(root.join("a.rs"), "fn a() {}\n").expect("写入失败");
    git_in(&root, &["add", "."]);
    git_in(&root, &["commit", "-m", "init"]);
    std::fs::write(root.join("a.rs"), "fn a() { 改过 }\n").expect("写入失败");
    let output = git::status(&root).expect("git 应能运行");
    let GitOutput::Text(raw) = output else {
        panic!("在仓库里跑 status 应当产出文本");
    };
    let status = parse_status(&raw);
    assert!(!status.branch.is_empty());
    let change = status
        .changes
        .iter()
        .find(|change| change.path == "a.rs")
        .expect("修改过的文件应在变更列表里");
    assert_eq!(change.unstaged, Some(GitFileStatus::Modified));
}

#[test]
fn git_diff_reads_real_repo_and_marks_added_lines() {
    if !git_available() {
        return;
    }
    let (_dir, root) = temp_repo();
    std::fs::write(root.join("a.rs"), "fn a() {}\n").expect("写入失败");
    git_in(&root, &["add", "."]);
    git_in(&root, &["commit", "-m", "init"]);
    std::fs::write(root.join("a.rs"), "fn a() {}\nfn b() {}\n").expect("写入失败");
    let output = git::diff(&root, "a.rs", false).expect("git 应能运行");
    let GitOutput::Text(raw) = output else {
        panic!("在仓库里跑 diff 应当产出文本");
    };
    let diff = parse_diff(&raw);
    assert!(
        diff.iter()
            .any(|line| line.kind == DiffLineKind::Add && line.text.contains("fn b()")),
        "diff 应包含新增行"
    );
}

#[test]
fn git_status_reports_missing_repo() {
    if !git_available() {
        return;
    }
    let dir = tempfile::tempdir().expect("临时目录应该能建");
    let output = git::status(dir.path()).expect("git 应能运行");
    assert!(matches!(output, GitOutput::NotRepo));
}

// ---- 应用层状态同步 ----

#[gpui::test]
fn applying_status_keeps_selection_in_sync(cx: &mut TestAppContext) {
    let app = cx.new(SiskinApp::new);
    app.update(cx, |app, _| {
        app.git_view.selected = Some(GitSelection {
            path: "a.rs".to_string(),
            staged: false,
            untracked: false,
        });
        // 文件还在变更里：diff 标记待刷新，内容保新。
        app.apply_git_status(Ok(GitOutput::Text("## main\0M  a.rs\0".into())));
        assert!(app.git_view.diff_dirty);
        assert!(app.git_view.error.is_none());
        // 文件从变更列表消失（外部提交 / 还原）：选中与 diff 清掉。
        app.apply_git_status(Ok(GitOutput::Text("## main\0".into())));
        assert!(app.git_view.selected.is_none());
        assert!(app.git_view.diff.is_none());
        // 不是仓库：错误态，状态清空。
        app.apply_git_status(Ok(GitOutput::NotRepo));
        assert!(matches!(app.git_view.error, Some(GitViewError::NotRepo)));
        assert!(app.git_view.status.is_none());
        // git 偶发失败：给一行提示，不炸。
        app.apply_git_status(Ok(GitOutput::Failed("boom".into())));
        assert!(matches!(app.git_view.error, Some(GitViewError::Message(_))));
    });
}

// ---- 渲染与交互 ----

#[gpui::test]
fn changes_tab_renders_files_and_opens_diff(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        app.agent_panel_set_open(true);
        app.select_agent_panel_tab(AgentPanelTab::Changes);
        // 不让 render 期间真的去跑 git：pending 置位后刷新直接跳过。
        app.git_view.pending_status = true;
        app.git_view.dirty = false;
        app.git_view.status = Some(parse_status(
            "## main\0M  src/ui/mod.rs\0?? docs/notes.md\0",
        ));
        app.git_view.diff = Some(parse_diff("+ 新增的一行\n fn a() {}\n"));
    });
    redraw(cx);
    assert!(
        cx.debug_bounds(leak_selector("git-change-0")).is_some(),
        "变更文件列表应当出现"
    );
    assert!(cx.debug_bounds(leak_selector("git-change-1")).is_some());
    click(cx, "git-change-0");
    redraw(cx);
    assert!(cx.debug_bounds("changes-back").is_some(), "应有返回按钮");
    assert!(
        cx.debug_bounds("git-diff-scroll").is_some(),
        "选中后应切到 diff 阅读"
    );
    click(cx, "changes-back");
    redraw(cx);
    assert!(
        cx.debug_bounds(leak_selector("git-change-0")).is_some(),
        "返回后应回到文件列表"
    );
}

#[gpui::test]
fn changes_tab_shows_not_repo_state(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        app.agent_panel_set_open(true);
        app.select_agent_panel_tab(AgentPanelTab::Changes);
        app.git_view.pending_status = true;
        app.git_view.dirty = false;
        app.git_view.error = Some(GitViewError::NotRepo);
    });
    redraw(cx);
    assert!(cx.debug_bounds("changes-empty").is_some());
}

#[gpui::test]
fn changes_tab_skips_clean_worktree(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        app.agent_panel_set_open(true);
        app.select_agent_panel_tab(AgentPanelTab::Changes);
        app.git_view.pending_status = true;
        app.git_view.dirty = false;
        app.git_view.status = Some(parse_status("## main\0"));
    });
    redraw(cx);
    assert!(cx.debug_bounds("changes-empty").is_some());
}
