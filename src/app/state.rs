// @Time    : 2026/11/13
// @Author  : fzf
// @FileName: state.rs
// @Software: Siskin

//! `SiskinApp` 的构造机械：`new` 把启动状态与焦点打成 `Boot`，`mechanical`
//! 一次性构出全部 56 个字段。拆开是结构门禁把单函数压在 60 行：56 字段
//! 的字面量放不进 `new` 本身（那里还要算启动状态）。

use std::sync::Arc;
use std::time::Instant;

use gpui::{Bounds, Pixels};

use super::{Boot, SiskinApp};
use crate::domain::RenderMetrics;
use crate::io::dbusmenu::MenuState;
use crate::settings::SettingsSection;
use crate::theme;

impl SiskinApp {
    /// 56 个字段一次构齐。`installed` 只用来挑 UI 字体族，
    /// `mono_fonts` 先取首个做等宽字体、再整体搬进 `mono_fonts`。
    #[rustfmt::skip]
    pub(super) fn mechanical(boot: Boot) -> Self {
        Self {
            sessions: boot.sessions, focus: boot.focus, active_pane: 0,
            pane_focus: std::collections::HashMap::new(), pane_bounds: std::collections::HashMap::new(),
            pane_area: Self::initial_pane_area(), pane_drag: None, scrollbar_drag: None,
            mono: boot.mono_fonts[0].clone().into(),
            ui: theme::ui_family(&boot.installed).to_string().into(),
            mono_fonts: boot.mono_fonts,
            palette: None,
            palette_recent: Vec::new(),
            surface: Default::default(),
            git_view: Default::default(),
            settings_section: SettingsSection::Appearance,
            settings: boot.settings,
            last_glass_appearance: None,
            system_dark: false,
            menu: None,
            menu_state: MenuState::Unavailable,
            color_edit: None,
            font_picker: None,
            close_request: None,
            session_scroll: gpui::ScrollHandle::new(),
            settings_scroll: gpui::ScrollHandle::new(),
            request_focus: false,
            directory_refreshed: Instant::now(),
            edit_bounds: Arc::new(std::sync::Mutex::new(None)),
            save_error: None,
            metrics: RenderMetrics::new(8., 18., 13., 8.),
            window_title: None,
            exit_on_child_exit: false,
            status: None,
            status_until: None,
            image_cache: Default::default(),
            agents: Vec::new(), agents_scanned: Instant::now(), prompt_edit: None,
            agent_ports: std::collections::HashMap::new(),
            agent_stats: std::collections::HashMap::new(), agent_stats_pending: false, agent_stats_at: None,
            agent_prs: std::collections::HashMap::new(), agent_prs_pending: false, agent_prs_at: None,
            window_id: 0,
            drag: None,
            event_sender: None,
            event_receiver: None,
            event_listening: false,
            grid_origin: Arc::new(std::sync::Mutex::new(None)),
            cursor_slot: Arc::new(std::sync::Mutex::new(None)),
            primary_queue: Vec::new(),
            clipboard_queue: Vec::new(),
            request_quit: false,
            pending_spec: None,
            dirty_since: None,
            restored: Vec::new(),
            search: None,
            tab_drag: None, tab_click_suppressed: false, tab_rename: None,
            preferences_path: None, preferences_loaded: false,
        }
    }

    /// 首帧 `refresh_metrics` 之前的分屏总框；第一帧就会被真实视口重算。
    pub(super) fn initial_pane_area() -> Bounds<Pixels> {
        Bounds::new(
            gpui::point(gpui::px(0.), gpui::px(82.)),
            gpui::size(gpui::px(1024.), gpui::px(768.)),
        )
    }
}
