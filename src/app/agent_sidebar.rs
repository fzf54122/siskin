// @Time    : 2026/11/11
// @Author  : fzf
// @FileName: agent_sidebar.rs
// @Software: Siskin

//! Agent 侧栏的应用层操作：开合、节流刷新、点击聚焦。
//!
//! 条目只读会话仓储推导（`domain::agent_sidebar::derive_entry`），
//! 会话新建 / 退出时仓储本身变了，下一次节流刷新自然同步，不另记
//! 增量状态；id 已不在仓储里时聚焦是空操作，不 crash。

use std::collections::HashMap;
use std::time::Instant;

use super::SiskinApp;
use crate::domain::InspectorTab;
use crate::domain::agent_sidebar::{
    AGENT_SCAN_INTERVAL, REFRESH_INTERVAL, derive_entry, has_failure,
};
use crate::io::procs;

/// AI 工作台右侧面板的开合与当前视图。默认收起，先保证终端主画布。
pub(crate) struct AgentPanelState {
    pub open: bool,
    pub tab: AgentPanelTab,
}

impl Default for AgentPanelState {
    fn default() -> Self {
        Self {
            open: false,
            tab: AgentPanelTab::Assistant,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum AgentPanelTab {
    #[default]
    Assistant,
    Tasks,
    Changes,
}

impl SiskinApp {
    /// 开合。打开那下强制刷新一次，免得先看到旧条目。
    pub(crate) fn toggle_agent_sidebar(&mut self) {
        if self.inspector_open {
            self.inspector_open = false;
        }
        self.workspace_ui.toggle_assistant();
        self.agent_panel.open = self.workspace_ui.inspector_tab().is_some();
        if self.agent_panel.open {
            self.agent_panel.tab = AgentPanelTab::Assistant;
        }
        self.agent_sidebar_cache.dirty = true;
        self.request_focus = true;
    }

    pub(crate) fn select_agent_panel_tab(&mut self, tab: super::AgentPanelTab) {
        self.agent_panel.tab = tab;
        self.workspace_ui.open_inspector(match tab {
            super::AgentPanelTab::Assistant => InspectorTab::Assistant,
            super::AgentPanelTab::Tasks => InspectorTab::Tasks,
            super::AgentPanelTab::Changes => InspectorTab::Changes,
        });
        self.agent_panel.open = true;
        if tab == super::AgentPanelTab::Tasks {
            self.agent_sidebar_cache.dirty = true;
        }
        // 变更页进来就立即拉一次 Git 状态，不等 1s 节流窗口。
        if tab == super::AgentPanelTab::Changes {
            self.git_view.dirty = true;
        }
    }

    /// 侧栏条目缓存：render 每帧都到，但最多 250ms 重算一次
    /// （`REFRESH_INTERVAL`），状态变化不直接触发重算，帧率不受拖累。
    /// 只在终端页 render 里调；设置页没有侧栏，不花这份钱。
    pub(crate) fn refresh_agent_sidebar(&mut self) {
        let cache = &mut self.agent_sidebar_cache;
        if !cache.dirty && cache.refreshed.elapsed() < REFRESH_INTERVAL {
            return;
        }
        let now = Instant::now();
        // Agent CLI 探测独立节流到 1s：遍历 `/proc` 全表比条目不便宜。
        // 主动刷新（开合 / 切 tab）不受它限制，进来立即重探。
        let rescan = cache.dirty || cache.agents_scanned.elapsed() >= AGENT_SCAN_INTERVAL;
        let agents = if rescan {
            let pids: Vec<i32> = self
                .sessions
                .iter()
                .filter_map(|(_, session)| session.pty().and_then(|pty| pty.child_pid()))
                .collect();
            let agents: HashMap<i32, String> = procs::agent_cli_names(&pids).into_iter().collect();
            cache.agents.clone_from(&agents);
            cache.agents_scanned = now;
            agents
        } else {
            cache.agents.clone()
        };
        cache.entries = self
            .sessions
            .iter()
            .map(|(_, session)| {
                let agent = session
                    .pty()
                    .and_then(|pty| pty.child_pid())
                    .and_then(|pid| agents.get(&pid).cloned());
                derive_entry(
                    session.id,
                    session.display_title(),
                    &session.state,
                    &session.shell_marks,
                    agent,
                    now,
                )
            })
            .collect();
        cache.refreshed = now;
        cache.dirty = false;
    }

    /// 收起时 tab 栏按钮上的红点：缓存条目里任一失败即亮。
    pub(crate) fn agent_sidebar_has_failure(&self) -> bool {
        has_failure(&self.agent_sidebar_cache.entries)
    }

    /// 点侧栏条目：先切到该会话所在的标签，再聚焦它所在的 pane。
    /// id 已不在仓储里（刚退出）时什么都不做，不 crash。
    pub(crate) fn focus_agent_session(&mut self, id: u64) {
        let Some(index) = self.tab_index_containing(id) else {
            return;
        };
        self.select_session(index);
        self.focus_pane(id);
        self.agent_sidebar_cache.dirty = true;
        self.request_focus = true;
    }

    pub(crate) fn agent_panel_open(&self) -> bool {
        self.workspace_ui.inspector_tab().is_some()
    }

    #[cfg(test)]
    pub(crate) fn agent_panel_tab(&self) -> super::AgentPanelTab {
        self.agent_panel.tab
    }

    pub(crate) fn agent_panel_set_open(&mut self, open: bool) {
        if open {
            self.workspace_ui
                .open_inspector(match self.agent_panel.tab {
                    AgentPanelTab::Assistant => InspectorTab::Assistant,
                    AgentPanelTab::Tasks => InspectorTab::Tasks,
                    AgentPanelTab::Changes => InspectorTab::Changes,
                });
        } else {
            self.workspace_ui.close_inspector();
        }
        self.agent_panel.open = open;
    }
}
