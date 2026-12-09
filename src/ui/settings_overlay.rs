// @Time    : 2026/12/8 09:10
// @Author  : fzf
// @FileName: settings_overlay.rs
// @Software: Siskin

//! 设置覆盖层：居中玻璃面板，左列分区、右侧内容，即改即存。
//! 点遮罩或 `Esc` 返回终端。

use super::*;

impl SiskinApp {
    pub(super) fn settings_overlay(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("settings-overlay")
            .debug_selector(|| "settings-overlay".into())
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(if p.dark { 0x0000_0080 } else { 0x0000_0040 }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    app.show_terminal();
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id("settings-panel")
                    .debug_selector(|| "settings-panel".into())
                    .w(px(880.))
                    .max_w(gpui::relative(0.92))
                    .h(gpui::relative(0.86))
                    .flex()
                    .rounded(px(10.))
                    .overflow_hidden()
                    .bg(rgba(self.settings.glass_surface(p.window, p.dark)))
                    .border_1()
                    .border_color(rgba(glass_edge(p)))
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(self.settings_sidebar(p, cx))
                    .child(self.settings_page(p, cx)),
            )
    }
}
