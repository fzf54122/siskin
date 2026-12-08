// @Time    : 2026/11/5 17:30
// @Author  : fzf
// @FileName: mod.rs
// @Software: Siskin

//! GPUI 视图，不直接碰 `std::process`。会话、PTY、配置都在 `app` 与 `io`。

mod agent_sidebar;
mod assistant_panel;
mod changes_panel;
mod close;
mod grid;
mod header;
mod icons;
mod input;
mod input_handler;
mod palette;
mod perch;
mod preview;
pub(crate) mod scrollbar;
mod session_navigation;
mod settings;
mod sidebar;
mod terminal;
mod terminal_mouse;
mod widgets;
mod workspace;

use crate::{
    app::{AgentPanelTab, ColorTarget, SiskinApp},
    settings::{Page, SettingsSection, ShellKind, ThemeMode},
    theme::{self, Palette},
};
use gpui::{
    Context, Div, FontWeight, KeyDownEvent, MouseButton, SharedString, Stateful, Window, div,
    prelude::*, px, rgb, rgba,
};
use header::Header;
use icons::{ChromeIcon, chrome_icon};
use widgets::*;

const APP_HEADER_HEIGHT: f32 = 62.;
const WORKSPACE_TAB_BAR_HEIGHT: f32 = 43.;
const TERMINAL_TOOLBAR_HEIGHT: f32 = 42.;
const SESSION_RAIL_WIDTH: f32 = 236.;
const COMPACT_RAIL_WIDTH: f32 = 58.;
const COMPACT_WORKSPACE_MAX_WIDTH: f32 = 1080.;
const STATUS_BAR_HEIGHT: f32 = 28.;
const SETTINGS_RAIL_WIDTH: f32 = 224.;
const HEADING_HEIGHT: f32 = 42.;
const INSPECTOR_WIDTH: f32 = 315.;

impl Render for SiskinApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme();
        self.sync_glass_appearance(window); // 开 → 请求背后模糊，关 → 不透明，只在变化时推
        let width = window.viewport_size().width.as_f32();
        self.refresh_directory(false);
        if self.page == Page::Terminal {
            self.refresh_metrics(window);
            // Agent 侧栏条目 250ms 节流重算：收起时也算，tab 栏的失败红点
            // 靠这份缓存亮；设置页没有侧栏，不花这份钱。
            self.refresh_agent_sidebar();
            // 窄窗隐藏检查器时不启动后台 Git 刷新。
            if self.workspace_layout(width).inspector
                && self.agent_panel.tab == AgentPanelTab::Changes
            {
                self.refresh_git_view(cx);
            }
        }
        if self.request_focus {
            self.focus.focus(window, cx);
            self.request_focus = false;
        }
        if self.request_quit {
            cx.quit();
        }
        self.sync_window_title(window);
        self.sync_clipboard(cx);
        self.flush_preferences_if_due();
        // 第二个实例转发过来的请求：先落成新会话，再刷新界面。
        if crate::io::instance::take_new_window_request() {
            self.new_session();
        }
        self.root_element(palette, width, cx)
    }
}

impl SiskinApp {
    fn workspace_layout(&self, width: f32) -> workspace::WorkspaceVisibility {
        workspace::WorkspaceVisibility::new(self.agent_panel_open(), self.page, width)
    }

    fn main_workspace(&mut self, p: &Palette, width: f32, cx: &mut Context<Self>) -> Div {
        let layout = self.workspace_layout(width);
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .gap(px(0.))
            .p(px(0.))
            .when(self.page != Page::Settings, |root| {
                root.child(self.session_navigation(layout, p, cx))
            })
            .when(self.page == Page::Settings, |root| {
                root.child(self.settings_sidebar(p, cx))
            })
            .child(self.workspace(p, layout, cx))
            .when(layout.inspector, |root| {
                root.child(self.agent_sidebar(p, cx))
            })
    }

    fn root_element(
        &mut self,
        palette: Palette,
        width: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id("siskin-root")
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if this.sync_clipboard_shortcut(&event.keystroke, cx) {
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                if let Some(handled) = this.handle_key(&event.keystroke) {
                    cx.notify();
                    cx.stop_propagation();
                    if matches!(handled, crate::app::Handled::Quit) {
                        cx.quit();
                    }
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .font_family(self.ui.clone())
            .text_size(px(14.))
            .text_color(rgb(palette.ink))
            // 玻璃画布：开着时整窗按玻璃透度半透明；终端底另按
            // 终端下限 0.92 透，文字仍不透明画在上面（验算见
            // `theme::glass`）。关掉玻璃即全窗实色。
            .bg(rgba(self.settings.glass_fill(palette.canvas)))
            // 设置与终端共享项目上下文与主题入口。
            .child(Header::render(self, &palette, cx))
            .child(
                div()
                    .id("main-workspace")
                    .debug_selector(|| "main-workspace".into())
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.main_workspace(&palette, width, cx)),
            )
            .when(self.palette.is_some(), |root| {
                root.child(self.command_palette(&palette, cx))
            })
            .when(self.close_request.is_some(), |root| {
                root.child(self.close_confirmation(&palette, cx))
            })
            .when(crate::domain::perf::is_enabled(), |root| {
                root.child(self.perf_overlay(&palette))
            })
    }

    fn workspace_footer(&self, p: &Palette) -> Stateful<Div> {
        let session = self.session();
        div()
            .id("global-status-bar")
            .debug_selector(|| "global-status-bar".into())
            .h(px(STATUS_BAR_HEIGHT))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(16.))
            .bg(rgb(p.window))
            .border_t_1()
            .border_color(rgb(p.hairline))
            .child(Self::status_dot(session, p))
            .child(
                label(session.display_title(), p.muted)
                    .text_size(px(10.))
                    .min_w_0()
                    .truncate(),
            )
            .child(
                detail(session.state.label(), p)
                    .text_size(px(10.))
                    .flex_shrink_0(),
            )
            .child(div().flex_1())
            .child(
                detail(format!("PTY · {} × {}", session.columns, session.rows), p)
                    .font_family(self.mono.clone())
                    .text_size(px(10.))
                    .flex_shrink_0(),
            )
            .child(detail("UTF-8", p).text_size(px(10.)))
    }

    /// P0 性能 overlay。只在采样开启时出现，只显示数字汇总，
    /// 不显示终端内容、命令或剪贴板。数字来自最近 600 帧窗口。
    fn perf_overlay(&self, palette: &Palette) -> Stateful<Div> {
        let text = crate::domain::perf::summary().one_line();
        let bg = self.settings.glass_surface(palette.window, palette.dark);
        div()
            .id("perf-overlay")
            .debug_selector(|| "perf-overlay".into())
            .absolute()
            .top(px(36.))
            .right(px(12.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(rgba(bg))
            .border_1()
            .border_color(rgba(glass_edge(palette)))
            .text_size(px(11.))
            .text_color(rgb(palette.ink))
            .child(text)
    }

    /// 窗口标题跟随最新 OSC 标题；没有时退回会话名。
    /// 只在变化时设置，避免每帧触发平台调用。
    fn sync_window_title(&mut self, window: &mut Window) {
        let title = match self.session().window_title.as_deref() {
            Some(title) => format!("{title} — Siskin"),
            None => format!("{} — Siskin", self.session().display_title()),
        };
        if self.window_title.as_ref() == Some(&title) {
            return;
        }
        window.set_window_title(&title);
        self.window_title = Some(title);
    }

    /// 用真实字形宽度推导 cell 尺寸，再据此算出网格行列数并同步给 PTY。
    /// 顺序必须是「先度量 → 再算行列 → 最后 resize」，否则会出现回环。
    fn refresh_metrics(&mut self, window: &mut Window) {
        let font_size = px(self.font_size());
        let font = gpui::font(self.font());
        let font_id = window.text_system().resolve_font(&font);
        let advance = window.text_system().advance(font_id, font_size, 'm');
        let cell_width = advance
            .as_ref()
            .map_or(self.font_size() * 0.6, |size| size.width.as_f32());
        let ascent = window.text_system().ascent(font_id, font_size).as_f32();
        let descent = window.text_system().descent(font_id, font_size).as_f32();
        let line_height = ((ascent + descent) * 1.25).max(self.font_size() * 1.15);
        const PADDING: f32 = 24.;
        let viewport = window.viewport_size();
        let layout = self.workspace_layout(viewport.width.as_f32());
        let rail_width = layout.rail_width();
        let side_width = if layout.inspector {
            INSPECTOR_WIDTH
        } else {
            0.
        };
        let top = APP_HEADER_HEIGHT + WORKSPACE_TAB_BAR_HEIGHT + TERMINAL_TOOLBAR_HEIGHT;
        let width = (viewport.width.as_f32() - rail_width - side_width).max(0.);
        let height = (viewport.height.as_f32() - top - STATUS_BAR_HEIGHT).max(0.);
        self.metrics =
            crate::domain::RenderMetrics::new(cell_width, line_height, self.font_size(), PADDING);
        self.resize_panes(gpui::Bounds::new(
            gpui::point(px(rail_width), px(top)),
            gpui::size(px(width), px(height)),
        ));
    }
}
