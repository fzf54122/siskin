// @Time    : 2026/11/5 17:30
// @Author  : fzf
// @FileName: mod.rs
// @Software: Siskin

//! GPUI 视图，不直接碰 `std::process`。会话、PTY、配置都在 `app` 与 `io`。
//! 布局：标题条 → 会话栏 + 终端（+ 可选右侧抽屉）；设置、指令层、关闭确认是浮层。

mod changes_panel;
mod close;
mod drawer;
mod grid;
mod grid_images;
mod icons;
mod input;
mod input_handler;
mod palette;
mod perch;
mod preview;
pub(crate) mod scrollbar;
mod session_rail;
mod settings;
mod settings_overlay;
mod terminal;
mod terminal_mouse;
mod titlebar;
mod widgets;
mod workspace;

use crate::{
    app::{ColorTarget, SiskinApp},
    domain::surface::Drawer,
    settings::{SettingsSection, ShellKind, ThemeMode},
    theme::{self, Palette},
};
use drawer::DRAWER_WIDTH;
use gpui::{
    Context, Div, FontWeight, KeyDownEvent, MouseButton, SharedString, Stateful, Window, div,
    prelude::*, px, rgb, rgba,
};
use icons::{ChromeIcon, chrome_icon};
use titlebar::TITLEBAR_HEIGHT;
use widgets::*;

const SETTINGS_RAIL_WIDTH: f32 = 224.;
const HEADING_HEIGHT: f32 = 42.;

impl Render for SiskinApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme();
        self.sync_glass_appearance(window); // 开 → 请求背后模糊，关 → 不透明，只在变化时推
        self.refresh_directory(false);
        self.refresh_metrics(window);
        // 只有变更抽屉打开时才启动后台 Git 刷新；标题条分支名用缓存。
        if self.surface.drawer() == Some(Drawer::Changes) {
            self.refresh_git_view(cx);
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
        let rail_collapsed = self.rail_collapsed(window.viewport_size().width.as_f32());
        self.root_element(palette, rail_collapsed, cx)
    }
}

impl SiskinApp {
    fn root_element(
        &mut self,
        palette: Palette,
        rail_collapsed: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let drawer = self.surface.drawer();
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
            .child(self.titlebar(&palette, cx))
            .child(
                div()
                    .id("main-workspace")
                    .debug_selector(|| "main-workspace".into())
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.session_rail(rail_collapsed, &palette, cx))
                    .child(
                        div()
                            .id("terminal-column")
                            .debug_selector(|| "terminal-column".into())
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .bg(rgb(palette.terminal))
                            .child(self.terminal_page(&palette, cx)),
                    )
                    .when_some(drawer, |row, drawer| {
                        row.child(self.drawer(drawer, &palette, cx))
                    }),
            )
            .when(self.status.is_some(), |root| {
                root.child(self.status_banner(&palette, cx))
            })
            .when(self.settings_open(), |root| {
                root.child(self.settings_overlay(&palette, cx))
            })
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

    /// P0 性能 overlay。只在采样开启时出现，只显示数字汇总，
    /// 不显示终端内容、命令或剪贴板。数字来自最近 600 帧窗口。
    fn perf_overlay(&self, palette: &Palette) -> Stateful<Div> {
        let text = crate::domain::perf::summary().one_line();
        let bg = self.settings.glass_surface(palette.window, palette.dark);
        div()
            .id("perf-overlay")
            .debug_selector(|| "perf-overlay".into())
            .absolute()
            .top(px(TITLEBAR_HEIGHT + 8.))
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
    /// 终端区 = 窗口 − 标题条 − 会话栏 − 抽屉（打开时）。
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
        let drawer_width = if self.surface.drawer().is_some() {
            DRAWER_WIDTH
        } else {
            0.
        };
        let rail_width = self.rail_width(viewport.width.as_f32());
        let width = (viewport.width.as_f32() - rail_width - drawer_width).max(0.);
        let height = (viewport.height.as_f32() - TITLEBAR_HEIGHT).max(0.);
        self.metrics =
            crate::domain::RenderMetrics::new(cell_width, line_height, self.font_size(), PADDING);
        self.resize_panes(gpui::Bounds::new(
            gpui::point(px(rail_width), px(TITLEBAR_HEIGHT)),
            gpui::size(px(width), px(height)),
        ));
    }
}
