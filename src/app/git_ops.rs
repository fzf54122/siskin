// @Time    : 2026/11/13
// @Author  : fzf
// @FileName: git_ops.rs
// @Software: Siskin

//! Git 变更页的应用层操作：节流刷新、后台采集、选中文件的 diff 拉取。
//!
//! git 跑在后台执行器上，结果回 UI 线程应用；`dirty` / `pending` 双向
//! 控制，保证同一时刻至多一个采集任务，render 永不卡在系统调用上。
//! 只读：这里只跑 status / diff，不写仓库；过期结果按选取丢弃。

use std::path::PathBuf;
use std::time::Instant;

use super::SiskinApp;
use crate::domain::git_changes::{
    DiffLine, DiffLineKind, GIT_REFRESH_INTERVAL, GitFileStatus, GitSelection, GitViewError,
    parse_diff, parse_status,
};
use crate::io::git::{self, GitOutput};

impl SiskinApp {
    /// Changes 页打开时 render 每帧都到：状态按 1s 节流刷新，
    /// diff 在待刷新（选中变化或状态变化）时拉取。
    pub(crate) fn refresh_git_view(&mut self, cx: &mut gpui::Context<Self>) {
        self.refresh_git_status(cx);
        self.refresh_git_diff(cx);
    }

    /// 仓库变了（切目录 / 切会话）就立即重算，不等节流窗口。
    fn refresh_git_status(&mut self, cx: &mut gpui::Context<Self>) {
        if self.git_view.pending_status {
            return;
        }
        if !self.git_view.dirty && self.git_view.refreshed.elapsed() < GIT_REFRESH_INTERVAL {
            return;
        }
        let Some(dir) = self.git_target_dir() else {
            return;
        };
        if self.git_view.dir.as_deref() != Some(dir.as_path()) {
            self.git_view.dirty = true;
        }
        if !self.git_view.dirty {
            return;
        }
        self.git_view.pending_status = true;
        self.git_view.dirty = false;
        self.git_view.refreshed = Instant::now();
        self.git_view.dir = Some(dir.clone());
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { git::status(&dir) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.apply_git_status(result);
                cx.notify();
            });
        })
        .detach();
    }

    /// 选中的文件有待刷新的 diff 就拉一次；untracked 没有 diff，
    /// 直接清掉待刷新标记，不发 git 进程。
    fn refresh_git_diff(&mut self, cx: &mut gpui::Context<Self>) {
        if !self.git_view.diff_dirty || self.git_view.pending_diff {
            return;
        }
        let Some(selection) = self.git_view.selected.clone() else {
            return;
        };
        if selection.untracked {
            self.git_view.diff = None;
            self.git_view.diff_dirty = false;
            return;
        }
        let Some(dir) = self.git_target_dir() else {
            return;
        };
        self.git_view.pending_diff = true;
        self.git_view.diff_dirty = false;
        let path = selection.path.clone();
        let staged = selection.staged;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { git::diff(&dir, &path, staged) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.apply_git_diff(&selection, result);
                cx.notify();
            });
        })
        .detach();
    }

    /// 采集结果应用：文本 → 解析入缓存；NotRepo / 失败 → 提示态，
    /// git 偶发失败保留旧数据，只在头部给一行提示。
    pub(crate) fn apply_git_status(&mut self, result: Result<GitOutput, String>) {
        self.git_view.pending_status = false;
        match result {
            Ok(GitOutput::Text(raw)) => self.apply_git_text(&raw),
            Ok(GitOutput::NotRepo) => {
                self.git_view.status = None;
                self.git_view.selected = None;
                self.git_view.diff = None;
                self.git_view.error = Some(GitViewError::NotRepo);
            }
            Ok(GitOutput::Failed(message)) | Err(message) => {
                self.git_view.error = Some(GitViewError::Message(message));
            }
        }
    }

    fn apply_git_text(&mut self, raw: &str) {
        let status = parse_status(raw);
        self.git_view.error = None;
        if let Some(selected) = self.git_view.selected.clone() {
            if status
                .changes
                .iter()
                .any(|change| change.path == selected.path)
            {
                // 文件还在变更里：内容可能变了，标记 diff 下次拉取。
                self.git_view.diff_dirty = true;
            } else {
                self.git_view.selected = None;
                self.git_view.diff = None;
            }
        }
        self.git_view.status = Some(status);
    }

    fn apply_git_diff(&mut self, selection: &GitSelection, result: Result<GitOutput, String>) {
        self.git_view.pending_diff = false;
        if self.git_view.selected.as_ref() != Some(selection) {
            // 选取已经换过：过期结果直接丢。
            return;
        }
        match result {
            Ok(GitOutput::Text(raw)) => self.git_view.diff = Some(parse_diff(&raw)),
            Ok(GitOutput::NotRepo) => {
                self.git_view.diff = None;
                self.git_view.error = Some(GitViewError::NotRepo);
            }
            Ok(GitOutput::Failed(message)) | Err(message) => {
                self.git_view.diff = Some(vec![DiffLine {
                    kind: DiffLineKind::Meta,
                    text: format!("读取 diff 失败：{message}"),
                }]);
            }
        }
    }

    /// 点一个变更文件：从当前状态里找到它，记录选中与 diff 取向
    /// （工作区 vs 暂存区），立即拉取；状态刷新回来后会再拉一次保新。
    pub(crate) fn select_git_change(&mut self, path: String, cx: &mut gpui::Context<Self>) {
        let Some(change) = self
            .git_view
            .status
            .as_ref()
            .and_then(|status| status.changes.iter().find(|c| c.path == path))
            .cloned()
        else {
            return;
        };
        let untracked =
            change.staged.is_none() && matches!(change.unstaged, Some(GitFileStatus::Untracked));
        let selection = GitSelection {
            path,
            staged: change.unstaged.is_none(),
            untracked,
        };
        if self.git_view.selected.as_ref() == Some(&selection) && !self.git_view.diff_dirty {
            return;
        }
        self.git_view.selected = Some(selection);
        self.git_view.diff = None;
        self.git_view.diff_dirty = true;
        self.refresh_git_diff(cx);
    }

    /// diff 页的「返回列表」。
    pub(crate) fn changes_back(&mut self) {
        self.git_view.selected = None;
        self.git_view.diff = None;
        self.git_view.diff_dirty = false;
    }

    /// Changes 页读取的目录：焦点 pane 的实时 cwd（/proc 探测），
    /// 探不到退回缓存的 `session.directory`。
    fn git_target_dir(&self) -> Option<PathBuf> {
        let session = self.session();
        session
            .pty()
            .and_then(|pty| pty.working_directory())
            .or_else(|| session.directory.clone())
    }
}
