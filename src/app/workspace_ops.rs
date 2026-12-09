// @Time    : 2026/11/5 17:42
// @Author  : fzf
// @FileName: workspace_ops.rs
// @Software: Siskin

use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::{Session, SiskinApp};
use crate::domain::surface::{Drawer, Overlay, Surface};
use crate::settings::SettingsSection;

impl SiskinApp {
    pub(crate) fn select_settings_section(&mut self, section: SettingsSection) {
        self.settings_section = section;
        self.color_edit = None;
        self.font_picker = None;
        self.settings_scroll
            .set_offset(gpui::point(gpui::px(0.), gpui::px(0.)));
    }

    /// 切换临时层；任何切换都收起编辑态，并请求把焦点交还视图根。
    pub(crate) fn set_surface(&mut self, surface: Surface) {
        self.commit_tab_rename();
        self.surface = surface;
        self.palette = None;
        self.color_edit = None;
        self.font_picker = None;
        self.search = None;
        self.request_focus = true;
    }

    pub(crate) fn open_settings(&mut self) {
        self.set_surface(self.surface.with_overlay(Overlay::Settings));
    }

    pub(crate) fn show_terminal(&mut self) {
        self.set_surface(self.surface.without_overlay());
    }

    pub(crate) fn toggle_drawer(&mut self, drawer: Drawer) {
        self.set_surface(self.surface.toggle_drawer(drawer));
    }

    /// 打开指定抽屉；已打开时保持不动。
    pub(crate) fn open_drawer(&mut self, drawer: Drawer) {
        if self.surface.drawer() != Some(drawer) {
            self.toggle_drawer(drawer);
        }
    }

    pub(crate) fn terminal_active(&self) -> bool {
        self.surface.terminal_has_focus()
    }

    pub(crate) fn settings_open(&self) -> bool {
        self.surface.overlay() == Some(Overlay::Settings)
    }

    pub(crate) fn directory_name(&self) -> String {
        self.session()
            .directory
            .as_deref()
            .and_then(std::path::Path::file_name)
            .map_or_else(
                || self.directory_label(),
                |name| name.to_string_lossy().into_owned(),
            )
    }

    pub(crate) fn select_session(&mut self, index: usize) {
        self.commit_tab_rename();
        if self.sessions.select(index) {
            self.restore_pane_focus();
            self.search = None;
            self.drag = None;
            self.pane_drag = None;
            self.session_scroll.scroll_to_item(index);
            self.refresh_directory(true);
            self.request_focus = true;
        }
    }

    pub(crate) fn cycle_session(&mut self, forward: bool) {
        self.sessions.cycle(forward);
        self.select_session(self.active_index());
        self.show_terminal();
    }

    pub(crate) fn new_session(&mut self) {
        self.commit_tab_rename();
        let directory = self
            .session()
            .pty()
            .and_then(|pty| pty.working_directory())
            .or_else(|| self.session().directory.clone());
        let id = self.sessions.next_id();
        let mut session = Session::starting(id, "终端", self.settings.shell);
        session.directory = directory;
        let index = self.sessions.add(session);
        self.active_pane = id;
        self.pane_focus.insert(id, id);
        let _ = self.spawn_session(index);
        self.session_scroll.scroll_to_item(index);
        self.mark_dirty();
        self.show_terminal();
    }

    pub(crate) fn refresh_directory(&mut self, force: bool) {
        if !force && self.directory_refreshed.elapsed() < Duration::from_millis(500) {
            return;
        }
        self.directory_refreshed = Instant::now();
        if let Some(directory) = self.session().pty().and_then(|pty| pty.working_directory()) {
            self.session_mut().directory = Some(directory);
        }
    }

    pub(crate) fn directory_label(&self) -> String {
        let Some(directory) = self.session().directory.as_ref() else {
            return "终端".into();
        };
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from)
            && let Ok(relative) = directory.strip_prefix(home)
        {
            return if relative.as_os_str().is_empty() {
                "~".into()
            } else {
                format!("~/{}", relative.display())
            };
        }
        directory.display().to_string()
    }
}

/// 右下角提示：3 秒后由事件循环清除，新提示重新计时。
pub(crate) const STATUS_TTL: std::time::Duration = std::time::Duration::from_secs(3);

/// 提示级别：决定右下角提示的边框色与文字色。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusLevel {
    #[expect(dead_code, reason = "渲染已为普通提示配色，暂无成功路径调用 set_info")]
    Info,
    Error,
}

/// 右下角提示的内容与级别。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub message: String,
    pub level: StatusLevel,
}

impl SiskinApp {
    /// 错误提示。现有调用点都是失败路径，保持原语义。
    pub(crate) fn set_status(&mut self, message: String) {
        self.show_status(message, StatusLevel::Error);
    }

    /// 普通提示，不按错误样式显示。
    #[expect(dead_code, reason = "预留给成功路径的普通提示，接入调用方后删除此标注")]
    pub(crate) fn set_info(&mut self, message: String) {
        self.show_status(message, StatusLevel::Info);
    }

    fn show_status(&mut self, message: String, level: StatusLevel) {
        self.status = Some(Status { message, level });
        self.status_until = Some(std::time::Instant::now() + STATUS_TTL);
    }

    /// 到期则清除提示，返回是否需要重绘。
    pub(crate) fn expire_status(&mut self, now: std::time::Instant) -> bool {
        match self.status_until {
            Some(until) if until <= now => {
                self.status_until = None;
                self.status.take().is_some()
            }
            _ => false,
        }
    }
}

impl SiskinApp {
    /// 设置里切换标签位置并落盘。
    pub(crate) fn set_tab_position(&mut self, position: crate::settings::TabPosition) {
        self.settings.tab_position = position;
        self.commit_settings();
    }
}
