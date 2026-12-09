// @Time    : 2026/12/8 09:10
// @Author  : fzf
// @FileName: titlebar.rs
// @Software: Siskin

//! 唯一常驻的界面条：会话标签 · 当前目录 · git 分支。
//! 红色只表示失败，其余状态不着色。

use super::*;
use crate::domain::SessionState;

pub(super) const TITLEBAR_HEIGHT: f32 = 28.;

impl SiskinApp {
    pub(super) fn titlebar(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let branch = self
            .git_view
            .status
            .as_ref()
            .map(|status| status.branch.clone())
            .filter(|branch| !branch.is_empty());
        // 分屏叶只活在所属标签的树里，不进标签栏。
        let tabs: Vec<Stateful<Div>> = self
            .tab_indices()
            .into_iter()
            // 「仅左栏」时标题条只留目录与分支，标签只在会话栏里。
            .filter(|_| self.settings.tab_position == crate::settings::TabPosition::Top)
            .filter_map(|index| {
                let session = self.sessions.get(index)?;
                Some(self.title_tab(index, session, p, cx))
            })
            .collect();
        div()
            .id("titlebar")
            .debug_selector(|| "titlebar".into())
            .h(px(TITLEBAR_HEIGHT))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(2.))
            .px(px(6.))
            .bg(rgba(self.settings.glass_surface(p.window, p.dark)))
            .border_b_1()
            .border_color(rgb(p.hairline))
            .child(
                div()
                    .id("titlebar-tabs")
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .min_w_0()
                    .overflow_x_scroll()
                    .track_scroll(&self.session_scroll)
                    .children(tabs),
            )
            .child(with_hint(
                chrome_action("titlebar-new-session", "+", p, cx, |app| app.new_session())
                    .h(px(20.))
                    .text_size(px(12.)),
                "新建会话 · Ctrl+Shift+N",
                p,
            ))
            .child(div().flex_1())
            .child(
                label(self.directory_label(), p.muted)
                    .font_family(self.mono.clone())
                    .text_size(px(11.))
                    .min_w_0()
                    .truncate(),
            )
            .when_some(branch, |bar, branch| {
                bar.child(
                    detail(format!("⎇ {branch}"), p)
                        .font_family(self.mono.clone())
                        .text_size(px(11.))
                        .ml(px(10.))
                        .flex_shrink_0(),
                )
            })
            .child(div().ml(px(6.)).flex_shrink_0().child(icon_action(
                "titlebar-settings",
                ChromeIcon::Settings,
                "设置 · Ctrl+,",
                self.settings_open(),
                crate::domain::Action::OpenSettings,
                p,
                cx,
            )))
    }

    fn title_tab(
        &self,
        index: usize,
        session: &crate::app::Session,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tab = self.title_tab_body(index, session, p, cx);
        with_hint(tab, Self::tab_hint(session), p)
    }

    /// 标签悬停文案：会话状态；有命令在跑时附上命令与已运行时长。
    fn tab_hint(session: &crate::app::Session) -> String {
        let state = session.state.label();
        match session.shell_marks.pending_command() {
            Some(pending) => format!(
                "{state} · {} · {}s",
                pending.text.as_deref().unwrap_or("命令"),
                pending.started_at.elapsed().as_secs()
            ),
            None => state,
        }
    }

    fn title_tab_body(
        &self,
        index: usize,
        session: &crate::app::Session,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = index == self.active_index();
        // 失败、后台未读、后台命令失败时才亮点；运行中的普通标签不画。
        let flagged =
            matches!(session.state, SessionState::Failed(_)) || session.attention.dot().is_some();
        div()
            .id(("session-tab", index))
            .debug_selector(move || format!("session-tab-{index}"))
            .h(px(22.))
            .max_w(px(180.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .pl(px(10.))
            .pr(px(4.))
            .rounded(px(4.))
            .cursor_pointer()
            .when(active, |tab| tab.bg(rgb(p.border)))
            .hover(|style| style.bg(rgb(p.hairline)))
            .when(self.tab_dragging(index), |tab| tab.opacity(0.5))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _, _, cx| {
                    app.start_tab_drag(index);
                    cx.notify();
                }),
            )
            .on_mouse_move(
                cx.listener(move |app, event: &gpui::MouseMoveEvent, _, cx| {
                    if event.pressed_button == Some(MouseButton::Left) && app.tab_drag.is_some() {
                        app.hover_tab_drag(index);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |app, _, _, cx| {
                    app.end_tab_drag();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |app, event: &gpui::ClickEvent, _, cx| {
                // 拖动换过位后松开会合成一次 click，吞掉，免得顺手选中落点标签。
                if app.tab_click_suppressed {
                    app.tab_click_suppressed = false;
                    return;
                }
                if event.click_count() >= 2 {
                    app.begin_tab_rename(index);
                } else {
                    app.select_session(index);
                }
                cx.notify();
            }))
            .when(flagged, |tab| {
                tab.child(
                    Self::status_dot(session, p).debug_selector(move || format!("tab-dot-{index}")),
                )
            })
            .child(
                label(
                    session.display_title(),
                    if active { p.ink } else { p.muted },
                )
                .text_size(px(12.))
                .min_w_0()
                .truncate(),
            )
            .child(Self::title_tab_close(index, p, cx))
    }

    /// 标签右侧的关闭按钮；点击不冒泡到标签，免得顺手选中。
    fn title_tab_close(index: usize, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id(("close-session", index))
            .debug_selector(move || format!("close-session-{index}"))
            .size(px(16.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(3.))
            .hover(|style| style.bg(rgb(p.border)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.close_session(index);
                cx.stop_propagation();
                cx.notify();
            }))
            .child(chrome_icon(ChromeIcon::Close, p.faint).size(px(10.)))
    }

    /// 状态点：运行中绿、启动中琥珀、失败红、已退出灰。
    pub(super) fn status_dot(session: &crate::app::Session, p: &Palette) -> Div {
        let color = Self::status_color(session, p);
        div()
            .size(px(6.))
            .flex_shrink_0()
            .rounded_full()
            .bg(rgb(color))
    }

    /// 状态点颜色：失败（含非 0 退出）红优先，其次未读强调色。
    pub(crate) fn status_color(session: &crate::app::Session, p: &Palette) -> u32 {
        let color = match session.state {
            SessionState::Starting => p.warn,
            SessionState::Running => p.success,
            SessionState::Failed(_) => p.error,
            SessionState::Exited(info) if info.code.is_some_and(|code| code != 0) => p.error,
            SessionState::Exited(_) => p.faint,
        };
        // 后台命令失败未查看：红点，优先于未读；其余情况下未读用强调色。
        use crate::domain::attention::AttentionDot;
        match session.attention.dot() {
            Some(AttentionDot::Failed) => p.error,
            Some(AttentionDot::Unread) if color != p.error => p.accent,
            _ => color,
        }
    }
}
