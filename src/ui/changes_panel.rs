// @Time    : 2026/11/13
// @Author  : fzf
// @FileName: changes_panel.rs
// @Software: Siskin

//! Git 变更页渲染：分支头 + 变更文件列表，选中后切换为 diff 阅读。
//! 只读：这里没有任何 Git 写操作；列表与 diff 全部来自
//! `domain::git_changes::GitView` 缓存，由 `app::git_ops` 后台刷新。

use super::*;
use crate::domain::git_changes::{DiffLine, DiffLineKind, GitChange, GitFileStatus, GitViewError};

impl SiskinApp {
    pub(super) fn changes_view(&self, p: &Palette, cx: &mut Context<Self>) -> gpui::AnyElement {
        div()
            .id("changes-panel")
            .debug_selector(|| "changes-panel".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.changes_header(p))
            .child(self.changes_body(p, cx))
            .into_any_element()
    }

    /// 顶部：标题 + 变更计数，右侧是当前分支。
    fn changes_header(&self, p: &Palette) -> Div {
        let count = self
            .git_view
            .status
            .as_ref()
            .map(|status| status.changes.len())
            .unwrap_or(0);
        let branch = self
            .git_view
            .status
            .as_ref()
            .map(|status| status.branch.clone())
            .unwrap_or_default();
        div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(14.))
            .py(px(10.))
            .border_b_1()
            .border_color(rgb(p.hairline))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(label("变更", p.ink).text_size(px(13.)))
                    .child(detail(format!("{count} 个文件"), p).text_size(px(10.))),
            )
            .when(!branch.is_empty(), |view| {
                view.child(label(branch, p.muted).text_size(px(11.)).truncate())
            })
    }

    /// 主体分派：非 Git 仓库 / 首次加载 → 空态；选中 → diff；否则列表。
    fn changes_body(&self, p: &Palette, cx: &mut Context<Self>) -> gpui::AnyElement {
        let not_repo = matches!(self.git_view.error, Some(GitViewError::NotRepo));
        if not_repo && self.git_view.status.is_none() {
            return self
                .changes_empty(
                    p,
                    "当前目录不是 Git 仓库",
                    "切到项目目录后会自动重试。这里只读：不扫描、不发送源码。",
                )
                .into_any_element();
        }
        if self.git_view.status.is_none() {
            return self
                .changes_empty(p, "正在读取 Git 状态…", "")
                .into_any_element();
        }
        if self.git_view.selected.is_some() {
            return self.diff_view(p, cx).into_any_element();
        }
        self.changes_list(p, cx).into_any_element()
    }

    fn changes_empty(&self, p: &Palette, title: &str, note: &str) -> Stateful<Div> {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .px(px(22.))
            .id("changes-empty")
            .debug_selector(|| "changes-empty".into())
            .child(chrome_icon(ChromeIcon::Type, p.muted).size(px(22.)))
            .child(label(title, p.ink).text_size(px(13.)))
            .when(!note.is_empty(), |view| {
                view.child(detail(note, p).text_size(px(11.)).line_height(px(17.)))
            })
    }

    fn changes_list(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("changes-list")
            .debug_selector(|| "changes-list".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .children(self.error_hint(p))
            .when(
                self.git_view
                    .status
                    .as_ref()
                    .is_none_or(|status| status.changes.is_empty()),
                |view| {
                    // 滚动容器里不用 flex_1 撑满（拿不到高度），
                    // 与任务列表的空态一样直接给一行说明。
                    view.child(
                        div()
                            .id("changes-empty")
                            .debug_selector(|| "changes-empty".into())
                            .p(px(14.))
                            .child(detail("工作区干净，没有未提交的变更。", p).text_size(px(12.))),
                    )
                },
            )
            .children(
                self.git_view
                    .status
                    .as_ref()
                    .map(|status| status.changes.clone())
                    .unwrap_or_default()
                    .iter()
                    .enumerate()
                    .map(|(index, change)| self.change_row(change, index, p, cx)),
            )
    }

    /// 采集失败但已有数据：列表顶部一行提示，不清空旧内容。
    fn error_hint(&self, p: &Palette) -> Option<Div> {
        let message = match &self.git_view.error {
            Some(GitViewError::Message(message)) => message.clone(),
            _ => return None,
        };
        Some(
            div()
                .px(px(12.))
                .py(px(6.))
                .child(label(format!("读取状态失败：{message}"), p.warn).text_size(px(10.))),
        )
    }

    fn change_row(
        &self,
        change: &GitChange,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let path = change.path.clone();
        div()
            .id(("git-change", index))
            .debug_selector(move || format!("git-change-{index}"))
            .px(px(12.))
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(p.tint)))
            .border_b_1()
            .border_color(rgb(p.hairline))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.select_git_change(path.clone(), cx);
                cx.notify();
            }))
            .child(status_badges(change, p))
            .child(
                label(path_text(change), p.ink)
                    .text_size(px(12.))
                    .flex_1()
                    .min_w_0()
                    .truncate(),
            )
    }

    /// diff 阅读：返回按钮 + 路径，下面是按行着色的 diff。
    fn diff_view(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let Some(selection) = self.git_view.selected.clone() else {
            return div().id("git-diff-none");
        };
        let source = if selection.staged {
            "暂存区 vs HEAD"
        } else {
            "工作区 vs 暂存区"
        };
        div()
            .id("git-diff")
            .debug_selector(|| "git-diff".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(rgb(p.hairline))
                    .child(action("changes-back", "← 返回", p, cx, |app| {
                        app.changes_back();
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                label(selection.path.clone(), p.ink)
                                    .text_size(px(12.))
                                    .truncate(),
                            )
                            .child(detail(source, p).text_size(px(10.))),
                    ),
            )
            .when(selection.untracked, |view| {
                view.child(
                    div().flex_1().flex().items_center().justify_center().child(
                        detail(
                            "未跟踪文件还没有进暂存区，没有 diff 可看。git add 之后再来看。",
                            p,
                        )
                        .text_size(px(11.))
                        .line_height(px(17.))
                        .px(px(22.)),
                    ),
                )
            })
            .when(!selection.untracked, |view| {
                view.child(
                    div()
                        .id("git-diff-scroll")
                        .debug_selector(|| "git-diff-scroll".into())
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .children(
                            self.git_view
                                .diff
                                .clone()
                                .unwrap_or_default()
                                .into_iter()
                                .map(|line| self.diff_line(line, p)),
                        ),
                )
            })
    }

    fn diff_line(&self, line: DiffLine, p: &Palette) -> Div {
        let (text_color, bg) = match line.kind {
            DiffLineKind::Add => (p.success, rgba((p.success << 8) | 0x24)),
            DiffLineKind::Del => (p.error, rgba((p.error << 8) | 0x24)),
            DiffLineKind::Hunk => (p.muted, rgba(0x00000000)),
            DiffLineKind::Meta => (p.faint, rgba(0x00000000)),
            DiffLineKind::Context => (p.ink, rgba(0x00000000)),
        };
        div().w_full().px(px(12.)).py(px(1.)).bg(bg).child(
            label(line.text, text_color)
                .font_family(self.mono.clone())
                .text_size(px(11.)),
        )
    }
}

fn status_badges(change: &GitChange, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .children(change.staged.map(|status| status_badge(status, p)))
        .children(change.unstaged.map(|status| status_badge(status, p)))
}

fn status_badge(status: GitFileStatus, p: &Palette) -> Div {
    let color = status_color(status, p);
    div()
        .px(px(4.))
        .py(px(1.))
        .rounded(px(3.))
        .bg(rgba((color << 8) | 0x2E))
        .child(label(status.badge(), color).text_size(px(10.)))
}

fn status_color(status: GitFileStatus, p: &Palette) -> u32 {
    match status {
        GitFileStatus::Modified => p.warn,
        GitFileStatus::Added => p.success,
        GitFileStatus::Deleted | GitFileStatus::Conflict => p.error,
        GitFileStatus::Renamed | GitFileStatus::Copied | GitFileStatus::TypeChange => p.accent,
        GitFileStatus::Untracked => p.muted,
    }
}

/// 重命名显示为「原路径 → 新路径」，其余就是路径本身。
fn path_text(change: &GitChange) -> String {
    match change.orig_path.clone() {
        Some(orig) => format!("{orig} → {}", change.path),
        None => change.path.clone(),
    }
}
