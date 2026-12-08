use super::*;
use crate::domain::Action;
use std::sync::{Arc, OnceLock};

pub(super) struct Header;

impl Header {
    pub(super) fn render(
        app: &SiskinApp,
        p: &Palette,
        cx: &mut Context<SiskinApp>,
    ) -> Stateful<Div> {
        div()
            .id("app-header")
            .debug_selector(|| "app-header".into())
            .h(px(APP_HEADER_HEIGHT))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(16.))
            .bg(rgb(p.window))
            .border_b_1()
            .border_color(rgb(p.hairline))
            .child(Self::brand(p))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .p(px(3.))
                    .rounded(px(6.))
                    .bg(rgb(p.sidebar))
                    .child(Self::mode(Page::Terminal, app.page, p, cx))
                    .child(Self::mode(Page::Perch, app.page, p, cx)),
            )
            .child(div().flex_1())
            .child(icon_action(
                "header-palette",
                ChromeIcon::Search,
                "命令面板 · Ctrl+K",
                false,
                Action::OpenPalette,
                p,
                cx,
            ))
            .child(icon_action(
                "nav-settings",
                ChromeIcon::Settings,
                "设置 · Ctrl+,",
                app.page == Page::Settings,
                Action::OpenSettings,
                p,
                cx,
            ))
    }

    fn mode(
        target: Page,
        current: Page,
        p: &Palette,
        cx: &mut Context<SiskinApp>,
    ) -> Stateful<Div> {
        let (id, title, icon, command, hint) = match target {
            Page::Perch => (
                "new-siskin-agent",
                "栖木",
                ChromeIcon::Perch,
                Action::OpenSiskinAgent,
                "本地上下文夹 · Ctrl+Shift+A",
            ),
            _ => (
                "header-terminal",
                "终端",
                ChromeIcon::Terminal,
                Action::OpenTerminal,
                "终端 · Ctrl+1",
            ),
        };
        let selected = current == target;
        with_hint(
            action(id, "", p, cx, move |app| {
                app.dispatch(command);
            })
            .flex()
            .items_center()
            .gap(px(7.))
            .rounded(px(4.))
            .text_size(px(12.))
            .bg(rgb(if selected { p.window } else { p.sidebar }))
            .border_color(rgb(if selected { p.border } else { p.sidebar }))
            .child(chrome_icon(icon, if selected { p.accent } else { p.muted }))
            .child(title),
            hint,
            p,
        )
    }

    fn brand(p: &Palette) -> Stateful<Div> {
        static LOGO: OnceLock<Arc<gpui::Image>> = OnceLock::new();
        let logo = LOGO.get_or_init(|| {
            Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../../assets/siskin-256.png").to_vec(),
            ))
        });
        div()
            .id("brand-mark")
            .debug_selector(|| "brand-mark".into())
            .flex()
            .items_center()
            .gap(px(6.))
            .pr(px(6.))
            .child(gpui::img(Arc::clone(logo)).size(px(32.)))
            .child(
                label("Siskin", p.ink)
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD),
            )
    }
}
