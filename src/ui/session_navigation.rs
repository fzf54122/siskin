use super::sidebar::side_action;
use super::*;
use crate::domain::Action;

impl SiskinApp {
    /// 设计稿中的固定会话导航：会话是导航对象，当前画布标签仍专注 pane。
    pub(super) fn session_navigation(
        &self,
        layout: super::workspace::WorkspaceVisibility,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let compact = layout.compact;
        div()
            .id("session-navigation")
            .debug_selector(|| "session-navigation".into())
            .w(px(layout.rail_width()))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .px(px(if compact { 5. } else { 10. }))
            .py(px(12.))
            .bg(rgb(p.sidebar))
            .border_r_1()
            .border_color(rgb(p.hairline))
            .child(
                div()
                    .h(px(30.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .when(compact, |head| head.justify_center())
                    .when(!compact, |head| {
                        head.px(px(7.))
                            .child(
                                label("会话", p.ink)
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                detail(self.sessions.len().to_string(), p)
                                    .text_size(px(10.))
                                    .ml(px(6.)),
                            )
                            .child(div().flex_1())
                    })
                    .child(icon_action(
                        "session-rail-new",
                        ChromeIcon::Plus,
                        "新建终端 · Ctrl+Shift+N",
                        false,
                        Action::NewSession,
                        p,
                        cx,
                    )),
            )
            .when(!compact, |rail| {
                rail.child(self.session_group_label("Siskin Agent", p))
            })
            .child(self.session_rail_agent_entry(compact, p, cx))
            .when(!compact, |rail| {
                rail.child(self.session_group_label("终端", p))
            })
            .child(
                div()
                    .id("session-rail-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(
                        self.tab_indices()
                            .into_iter()
                            .map(|index| self.session_navigation_item(index, compact, p, cx)),
                    ),
            )
            .child(Self::session_rail_actions(compact, p, cx))
    }

    fn session_rail_actions(compact: bool, p: &Palette, cx: &mut Context<Self>) -> Div {
        let actions = [
            (
                "session-rail-palette",
                "命令面板",
                ChromeIcon::Terminal,
                Action::OpenPalette,
            ),
            (
                "session-rail-settings",
                "设置",
                ChromeIcon::Settings,
                Action::OpenSettings,
            ),
        ];
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .pt(px(8.))
            .border_t_1()
            .border_color(rgb(p.hairline))
            .when(compact, |bar| bar.items_center().gap(px(6.)))
            .children(actions.map(|(id, title, icon, action)| {
                if compact {
                    icon_action(id, icon, title, false, action, p, cx)
                } else {
                    side_action(id, title, "", icon, p, cx, move |app| {
                        app.dispatch(action);
                    })
                }
            }))
    }

    fn session_group_label(&self, title: &'static str, p: &Palette) -> Div {
        div()
            .mt(px(14.))
            .mb(px(4.))
            .px(px(8.))
            .text_size(px(10.))
            .text_color(rgb(p.faint))
            .child(title)
    }

    /// Siskin Agent 的导航入口：进入其配置状态，不启动任何外部 CLI。
    fn session_rail_agent_entry(
        &self,
        compact: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id("session-rail-siskin-agent")
            .debug_selector(|| "session-rail-siskin-agent".into())
            .h(px(44.))
            .mb(px(4.))
            .px(px(9.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(p.window)))
            .on_click(cx.listener(|app, _, _, cx| {
                app.dispatch(Action::OpenSiskinAgent);
                cx.notify();
            }))
            .when(compact, |row| {
                with_hint(
                    row.justify_center()
                        .child(chrome_icon(ChromeIcon::Perch, p.accent)),
                    format!("栖木 · Siskin Agent · {}", self.siskin_agent.label()),
                    p,
                )
            })
            .when(!compact, |row| {
                row.when(self.page == Page::Perch, |row| row.bg(rgb(p.tint)))
                    .child(chrome_icon(ChromeIcon::Perch, p.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(label("栖木", p.ink).text_size(px(12.)))
                            .child(
                                detail("本地上下文夹", p)
                                    .text_size(px(9.))
                                    .mt(px(2.))
                                    .truncate(),
                            ),
                    )
            })
    }

    fn session_navigation_item(
        &self,
        index: usize,
        compact: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(session) = self.sessions.get(index) else {
            return div().id(("session-rail-missing", index));
        };
        let selected = self.page == Page::Terminal && index == self.active_index();
        let session_detail = format!("{} · {}", session.kind.name(), session.state.label());
        div()
            .id(("session-rail", index))
            .debug_selector(move || format!("session-rail-{index}"))
            .relative()
            .h(px(44.))
            .mb(px(4.))
            .px(px(9.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(if selected { p.border } else { p.sidebar }))
            .bg(rgb(if selected { p.window } else { p.sidebar }))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(p.window)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.select_session(index);
                app.set_page(Page::Terminal);
                app.request_focus = true;
                cx.notify();
            }))
            .when(selected, |view| {
                view.child(
                    div()
                        .absolute()
                        .left(px(-1.))
                        .top(px(10.))
                        .bottom(px(10.))
                        .w(px(3.))
                        .rounded_full()
                        .bg(rgb(p.accent)),
                )
            })
            .when(compact, |row| {
                with_hint(
                    row.justify_center().child(chrome_icon(
                        ChromeIcon::Terminal,
                        if selected { p.accent } else { p.muted },
                    )),
                    format!("{} · {}", session.display_title(), session.state.label()),
                    p,
                )
            })
            .when(!compact, |row| {
                row.child(Self::status_dot(session, p)).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            label(session.display_title(), p.ink)
                                .text_size(px(12.))
                                .truncate(),
                        )
                        .child(
                            detail(session_detail, p)
                                .text_size(px(10.))
                                .mt(px(2.))
                                .truncate(),
                        ),
                )
            })
    }
}
