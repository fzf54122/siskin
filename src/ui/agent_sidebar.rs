// @Time    : 2026/11/11
// @Author  : fzf
// @FileName: agent_sidebar.rs
// @Software: Siskin

//! Agent 侧栏渲染：只呈现已有会话的状态。条目读 `agent_sidebar_cache.entries`
//! 缓存（250ms 节流重算），点击聚焦、失败给徽章；与命令面板、ghost
//! text、滚动条互不冲突——它是主工作区右侧的一块独立面板，不盖终端。

use super::assistant_panel::AssistantPanel;
use super::*;
use crate::app::AgentPanelTab;
use crate::domain::agent_sidebar::{AgentEntry, EntryStatus};

impl SiskinApp {
    pub(super) fn agent_sidebar(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("agent-sidebar")
            .debug_selector(|| "agent-sidebar".into())
            .w(px(INSPECTOR_WIDTH))
            .flex_shrink_0()
            .relative()
            .bg(rgb(p.window))
            .border_l_1()
            .overflow_hidden()
            .border_color(rgb(p.hairline))
            .child(
                div()
                    .w_full()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(self.agent_panel_tabs(p, cx))
                    .child(self.agent_panel_content(p, cx)),
            )
    }

    fn agent_panel_content(&self, p: &Palette, cx: &mut Context<Self>) -> gpui::AnyElement {
        match self.agent_panel.tab {
            AgentPanelTab::Assistant => AssistantPanel::render(self, p, cx),
            AgentPanelTab::Tasks => self.task_panel(p, cx).into_any_element(),
            AgentPanelTab::Changes => self.changes_view(p, cx).into_any_element(),
        }
    }

    fn agent_panel_tabs(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("agent-panel-tabs")
            .debug_selector(|| "agent-panel-tabs".into())
            .h(px(WORKSPACE_TAB_BAR_HEIGHT))
            .flex_shrink_0()
            .flex()
            .items_end()
            .gap(px(0.))
            .px(px(8.))
            .py(px(0.))
            .bg(rgb(p.window))
            .border_b_1()
            .border_color(rgb(p.hairline))
            .child(self.agent_panel_tab_button(
                "agent-tab-assistant",
                "助手",
                AgentPanelTab::Assistant,
                p,
                cx,
            ))
            .child(self.agent_panel_tab_button(
                "agent-tab-tasks",
                "任务",
                AgentPanelTab::Tasks,
                p,
                cx,
            ))
            .child(self.agent_panel_tab_button(
                "agent-tab-changes",
                "变更",
                AgentPanelTab::Changes,
                p,
                cx,
            ))
            .child(
                icon_action(
                    "close-agent-sidebar",
                    ChromeIcon::Close,
                    "关闭检查器",
                    false,
                    crate::domain::Action::ToggleAgentSidebar,
                    p,
                    cx,
                )
                .mb(px(5.)),
            )
    }

    fn agent_panel_tab_button(
        &self,
        id: &'static str,
        title: &'static str,
        tab: AgentPanelTab,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selected = self.agent_panel.tab == tab;
        div()
            .id(id)
            .debug_selector(move || id.into())
            .flex_1()
            .relative()
            .h(px(34.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_size(px(12.))
            .text_color(rgb(if selected { p.ink } else { p.muted }))
            .bg(rgb(p.window))
            .hover(|style| style.bg(rgb(p.tint)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.select_agent_panel_tab(tab);
                cx.notify();
            }))
            .when(selected, |view| {
                view.child(
                    div()
                        .absolute()
                        .bottom(px(0.))
                        .left(px(8.))
                        .right(px(8.))
                        .h(px(2.))
                        .bg(rgb(p.accent)),
                )
            })
            .child(title)
    }

    fn task_panel(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("agent-sidebar-body")
            .debug_selector(|| "agent-sidebar-body".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                detail(
                    "以下是 shell 的 OSC 133 命令状态，不是 AI Agent 运行状态。",
                    p,
                )
                .text_size(px(10.))
                .line_height(px(16.))
                .px(px(12.))
                .py(px(9.)),
            )
            .child(
                div()
                    .id("agent-task-list")
                    .debug_selector(|| "agent-task-list".into())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .when(self.agent_sidebar_cache.entries.is_empty(), |view| {
                        view.child(detail("暂无终端任务", p).text_size(px(12.)).p(px(12.)))
                    })
                    .children(
                        self.agent_sidebar_cache
                            .entries
                            .iter()
                            .map(|entry| self.agent_entry(entry, p, cx)),
                    ),
            )
    }

    /// 一条会话：状态点 + 标题 + 失败徽章，第二行是当前 / 最近命令，
    /// 第三行是状态文案（耗时 / 退出码）。点整条聚焦到对应会话。
    fn agent_entry(
        &self,
        entry: &AgentEntry,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = entry.session_id;
        let active = id == self.active_pane;
        let dot = Self::agent_status_color(entry.status, p);
        let failed = entry.failed;
        let command = entry.command.clone();
        div()
            .id(("agent-entry", id))
            .debug_selector(move || format!("agent-entry-{id}"))
            .px(px(12.))
            .py(px(8.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .cursor_pointer()
            .bg(rgb(if active { p.tint } else { 0x00000000 }))
            .hover(|style| style.bg(rgb(p.tint)))
            .border_b_1()
            .border_color(rgb(p.hairline))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.focus_agent_session(id);
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .size(px(6.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(dot)),
                    )
                    .child(
                        label(entry.title.clone(), if active { p.ink } else { p.muted })
                            .text_size(px(12.))
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .when(active, |view| view.font_weight(FontWeight::MEDIUM)),
                    )
                    .when(failed || entry.agent.is_some(), |view| {
                        view.child(Self::entry_badges(id, failed, entry.agent.as_deref(), p))
                    }),
            )
            .when(command.is_some(), |view| {
                view.child(
                    label(command.unwrap_or_default(), p.ink)
                        .font_family(self.mono.clone())
                        .text_size(px(12.))
                        .truncate(),
                )
            })
            .child(detail(entry.detail.clone(), p).text_size(px(11.)))
    }

    /// 标题行右侧的徽章组：失败徽章（OSC 133 命令失败）+ Agent CLI
    /// 徽章（`/proc` 识别出的 CLI 名）。两者互不顶掉、各说各的；
    /// 都不命中时整组不渲染。
    fn entry_badges(id: u64, failed: bool, agent: Option<&str>, p: &Palette) -> Div {
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .when(failed, |view| {
                view.child(
                    div()
                        .id(("agent-failed-badge", id))
                        .debug_selector(move || format!("agent-failed-badge-{id}"))
                        .px(px(5.))
                        .py(px(1.))
                        .rounded(px(3.))
                        .bg(rgb(p.error))
                        .child(label("失败", 0xFFFFFF).text_size(px(10.))),
                )
            })
            .when(agent.is_some(), |view| {
                let name = agent.unwrap_or_default().to_string();
                view.child(
                    div()
                        .id(("agent-badge", id))
                        .debug_selector(move || format!("agent-badge-{id}"))
                        .px(px(5.))
                        .py(px(1.))
                        .rounded(px(3.))
                        .bg(rgb(p.accent))
                        .child(label(name, 0xFFFFFF).text_size(px(10.))),
                )
            })
    }

    /// 状态点颜色：tab 栏 `status_dot` 的同款映射，运行中与完成都是绿，
    /// 失败红、启动中琥珀、空闲与已退出灰，文案区分运行中与完成。
    fn agent_status_color(status: EntryStatus, p: &Palette) -> u32 {
        match status {
            EntryStatus::Starting => p.warn,
            EntryStatus::Running | EntryStatus::Succeeded => p.success,
            EntryStatus::Failed | EntryStatus::SpawnFailed => p.error,
            EntryStatus::Idle | EntryStatus::Exited => p.faint,
        }
    }
}
