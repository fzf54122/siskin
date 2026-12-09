// @Time    : 2026/11/4 23:30
// @Author  : fzf
// @FileName: appearance.rs
// @Software: Siskin

use super::*;

impl SiskinApp {
    pub(super) fn appearance_settings(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(28.))
            .child(
                group()
                    .child(group_heading("界面", "", p))
                    .child(form_row(
                        "颜色模式",
                        "跟随桌面，或使用固定的浅色、深色外观。",
                        div()
                            .w_full()
                            .h(px(33.))
                            .flex()
                            .rounded(px(3.))
                            .border_1()
                            .border_color(rgb(p.border))
                            .children(
                                ThemeMode::ALL
                                    .into_iter()
                                    .enumerate()
                                    .map(|(index, mode)| self.theme_choice(index, mode, p, cx)),
                            ),
                        p,
                    ))
                    .child(self.color_field("color-accent", "强调色", ColorTarget::Accent, p, cx)),
            )
            .child(self.custom_colors(p, cx))
            .child(
                group()
                    .child(group_heading("玻璃效果", "", p))
                    .child(form_row(
                        "玻璃效果",
                        "整窗玻璃：终端底色也透出桌面壁纸（终端底不低于 0.92 不透明度，保住文字对比度），浮层（命令面板、搜索条、侧栏、弹窗）用磨砂半透明底。KDE Plasma Wayland 下窗口背后真模糊，其余桌面为半透明近似。",
                        self.glass_toggle_control(p, cx),
                        p,
                    ))
                    .child(form_row(
                        "玻璃透度",
                        "浮层底色不透明度；三档均按 WCAG 4.5:1 校验过文字对比度。终端底不低于 0.92，不随最通透那档走。关闭玻璃效果时暂不生效。",
                        self.glass_opacity_control(p, cx),
                        p,
                    )),
            )
    }

    /// 标签位置按钮：当前项用选区底色高亮，点击即切换并落盘。
    pub(super) fn tab_position_choice(
        &self,
        id: &'static str,
        position: crate::settings::TabPosition,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        action(id, position.name(), p, cx, move |app| {
            app.set_tab_position(position)
        })
        .when(self.settings.tab_position == position, |view| {
            view.bg(rgb(p.tint))
        })
    }

    /// 玻璃开关按钮：显示当前状态，点击即切换并落盘。
    fn glass_toggle_control(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let enabled = self.settings.glass;
        action(
            "glass-toggle",
            if enabled { "已开启" } else { "已关闭" },
            p,
            cx,
            |app| app.toggle_glass(),
        )
        .when(enabled, |view| view.bg(rgb(p.tint)))
    }

    /// 透度三档按钮：当前档用选区底色高亮，点击即切换并落盘。
    fn glass_opacity_control(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let selected = theme::glass::nearest_step(self.settings.glass_opacity);
        div()
            .flex()
            .gap(px(8.))
            .child(self.glass_opacity_button(0, "glass-opacity-0", selected == 0, p, cx))
            .child(self.glass_opacity_button(1, "glass-opacity-1", selected == 1, p, cx))
            .child(self.glass_opacity_button(2, "glass-opacity-2", selected == 2, p, cx))
    }

    fn glass_opacity_button(
        &self,
        index: usize,
        id: &'static str,
        selected: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let value = theme::glass::GLASS_OPACITY_STEPS[index].0;
        let name = theme::glass::GLASS_OPACITY_STEPS[index].1;
        action(id, name, p, cx, move |app| app.set_glass_opacity(value)).when(selected, |view| {
            view.bg(rgb(p.tint)).font_weight(FontWeight::MEDIUM)
        })
    }

    fn theme_choice(
        &self,
        index: usize,
        mode: ThemeMode,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selected = self.settings.mode == mode;
        div()
            .id(("theme-mode", index))
            .debug_selector(move || format!("theme-mode-{index}"))
            .relative()
            .h_full()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .justify_center()
            .focusable()
            .text_size(px(11.))
            .text_color(rgb(if selected { p.ink } else { p.muted }))
            .cursor_pointer()
            .focus(|style| style.bg(rgb(p.tint)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.set_theme_mode(mode);
                cx.notify();
            }))
            .on_key_down(cx.listener(move |app, event: &KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    app.set_theme_mode(mode);
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .when(index > 0, |view| {
                view.border_l_1().border_color(rgb(p.hairline))
            })
            .when(selected, |view| {
                view.font_weight(FontWeight::MEDIUM).child(
                    div()
                        .absolute()
                        .bottom(px(0.))
                        .left(px(10.))
                        .right(px(10.))
                        .h(px(2.))
                        .bg(rgb(p.accent)),
                )
            })
            .child(mode.name())
    }
}
