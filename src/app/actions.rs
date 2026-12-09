// @Time    : 2026/11/5 17:05
// @Author  : fzf
// @FileName: actions.rs
// @Software: Siskin

//! 动作执行。菜单、命令面板、快捷键只产出 `Action`，真正的分支全部收敛
//! 在 `Action::run`；新增动作只需加枚举项和一条臂。

use crate::app::SiskinApp;
use crate::domain::{Action, ActionEffect};

impl Action {
    pub(crate) fn run(self, app: &mut SiskinApp) -> ActionEffect {
        // 命令面板的“最近操作”从这里统一记：菜单、快捷键、面板
        // 三处入口都走 `run`，打开面板本身不记。
        if self != Action::OpenPalette {
            app.record_recent(self);
        }
        match self {
            Action::NewSession => app.new_session(),
            Action::CloseSession => app.close_session(app.active_index()),
            Action::Clear => app.clear_screen(),
            Action::Quit => {
                app.request_exit();
                return if app.request_quit {
                    ActionEffect::Quit
                } else {
                    ActionEffect::Redraw
                };
            }
            Action::OpenPalette => app.open_palette(),
            Action::OpenSettings => app.open_settings(),
            Action::OpenTerminal => app.set_surface(Default::default()),
            Action::CycleThemeMode => app.cycle_theme(),
            Action::SetTheme(theme) => app.set_theme(theme),
            Action::FontLarger => app.step_font(true),
            Action::FontSmaller => app.step_font(false),
            Action::NextSession => app.cycle_session(true),
            Action::PreviousSession => app.cycle_session(false),
            Action::SplitHorizontal => app.split_pane(crate::app::SplitDirection::Horizontal),
            Action::SplitVertical => app.split_pane(crate::app::SplitDirection::Vertical),
            Action::FocusNextPane => app.focus_pane_cycle(true),
            Action::FocusPrevPane => app.focus_pane_cycle(false),
            Action::ClosePane => app.close_pane(app.active_pane),
            Action::SetShell(kind) => app.set_shell(kind),
            Action::ScrollPageUp => app.scroll_page(true),
            Action::ScrollPageDown => app.scroll_page(false),
            Action::ScrollToTop => app.scroll_to_top(),
            Action::ScrollToBottom => app.scroll_to_bottom(),
            Action::NextCommand => app.jump_command(true),
            Action::PreviousCommand => app.jump_command(false),
            Action::OpenSearch => app.open_search(),
            Action::TogglePerf => app.toggle_perf(),
            Action::ToggleGlass => app.toggle_glass(),
            Action::ToggleRail => app.toggle_rail(),
            Action::CapturePerchSelection => app.capture_perch_selection(),
            Action::ToggleCommandsDrawer
            | Action::TogglePerchDrawer
            | Action::ToggleAgentsDrawer
            | Action::ToggleChangesDrawer => self.toggle_drawer_action(app),
            Action::OpenSessionLayer => app.open_session_layer(),
            Action::CycleGlassOpacity => app.cycle_glass_opacity(),
            Action::RenameSession => app.rename_active_tab(),
        }
        app.sync_menu();
        ActionEffect::Redraw
    }

    /// 抽屉开关。代理抽屉只在扫到 Agent CLI 时可开。
    fn toggle_drawer_action(self, app: &mut SiskinApp) {
        use crate::domain::surface::Drawer;
        let drawer = match self {
            Action::ToggleCommandsDrawer => Drawer::Commands,
            Action::TogglePerchDrawer => Drawer::Perch,
            Action::ToggleAgentsDrawer if !app.agents.is_empty() => Drawer::Agents,
            Action::ToggleChangesDrawer => Drawer::Changes,
            _ => return,
        };
        app.toggle_drawer(drawer);
    }
}
