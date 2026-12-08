use super::*;
use crate::app::perch::Source;
use crate::domain::Action;

impl SiskinApp {
    pub(super) fn perch_page(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("perch-page")
            .debug_selector(|| "perch-page".into())
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .bg(rgb(p.window))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(18.))
                    .h(px(43.))
                    .border_b_1()
                    .border_color(rgb(p.hairline))
                    .child(icon_action(
                        "perch-back",
                        ChromeIcon::Back,
                        "返回终端 · Esc",
                        false,
                        Action::OpenTerminal,
                        p,
                        cx,
                    ))
                    .child(
                        label(self.directory_name(), p.ink)
                            .text_size(px(12.))
                            .truncate(),
                    )
                    .child(detail(format!("/  {}", self.session().display_title()), p).truncate()),
            )
            .child(
                div()
                    .max_w(px(840.))
                    .mx_auto()
                    .p(px(28.))
                    .child(self.perch_heading(p))
                    .child(self.clipping_row(Source::Directory, p, cx))
                    .child(self.clipping_row(Source::Command, p, cx))
                    .when(
                        self.session().perch.get(Source::Selection).is_some(),
                        |content| content.child(self.clipping_row(Source::Selection, p, cx)),
                    )
                    .child(self.clipping_footer(p, cx))
                    .child(self.perch_runtime(p, cx)),
            )
    }

    fn perch_heading(&self, p: &Palette) -> Div {
        div()
            .pt(px(12.))
            .pb(px(20.))
            .child(
                label("SISKIN   /   PERCH", p.accent)
                    .font_family(self.mono.clone())
                    .text_size(px(11.)),
            )
            .child(
                label("本地上下文夹", p.ink)
                    .text_size(px(24.))
                    .font_weight(FontWeight::MEDIUM)
                    .mt(px(5.)),
            )
            .child(
                detail(
                    format!(
                        "分屏 {:02}  ·  {}",
                        self.active_pane + 1,
                        self.session().kind.name()
                    ),
                    p,
                )
                .mt(px(8.)),
            )
    }

    fn clipping_row(&self, source: Source, p: &Palette, cx: &mut Context<Self>) -> Div {
        let (id, number, missing) = match source {
            Source::Directory => ("perch-directory", "01", "当前目录未知"),
            Source::Command => ("perch-command", "02", "暂无 OSC 133 命令记录"),
            Source::Selection => ("perch-selection", "03", "没有已收录的选区"),
        };
        let pinned = self.session().perch.get(source);
        let value = pinned.or_else(|| self.session().clipping_source(source));
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .py(px(16.))
            .border_t_1()
            .border_color(rgb(p.hairline))
            .child(
                label(number, if pinned.is_some() { p.accent } else { p.muted })
                    .font_family(self.mono.clone())
                    .text_size(px(12.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(label(source.title(), p.ink).text_size(px(14.)))
                    .child(
                        detail(value.unwrap_or(missing).to_owned(), p)
                            .font_family(self.mono.clone())
                            .text_size(px(12.))
                            .truncate()
                            .mt(px(6.)),
                    ),
            )
            .when(value.is_some(), |row| {
                row.child(with_hint(
                    action(id, "", p, cx, move |app| {
                        app.session_mut().toggle_clipping(source)
                    })
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(chrome_icon(
                        if pinned.is_some() {
                            ChromeIcon::Close
                        } else {
                            ChromeIcon::Plus
                        },
                        p.accent,
                    ))
                    .child(if pinned.is_some() {
                        "移除"
                    } else {
                        "收进夹中"
                    }),
                    value.unwrap_or_default().to_owned(),
                    p,
                ))
            })
    }

    fn clipping_footer(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let count = Source::ALL
            .into_iter()
            .filter(|s| self.session().perch.get(*s).is_some())
            .count();
        div()
            .border_t_1()
            .border_color(rgb(p.hairline))
            .py(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .child(detail(format!("已收录 {count} 项  ·  仅本次分屏"), p))
            .when(count > 0, |row| {
                row.child(action("perch-copy", "复制上下文", p, cx, |app| {
                    if let Some(text) = app.session().perch.summary() {
                        app.clipboard_queue.push(text);
                    }
                }))
            })
    }

    fn perch_runtime(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        div()
            .mt(px(24.))
            .border_l_2()
            .border_color(rgb(p.accent))
            .bg(rgb(p.tint))
            .p(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(chrome_icon(ChromeIcon::Spark, p.accent))
                            .child(label("Siskin Agent · 运行时未接入", p.ink).text_size(px(13.))),
                    )
                    .child(detail("不发送上下文，不执行命令。", p).mt(px(4.))),
            )
            .child(action("perch-settings", "Agent 设置", p, cx, |app| {
                app.set_page(Page::Settings);
                app.select_settings_section(SettingsSection::SiskinAgent);
            }))
    }
}
