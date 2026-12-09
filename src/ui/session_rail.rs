// @Time    : 2026/12/8 09:40
// @Author  : fzf
// @FileName: session_rail.rs
// @Software: Siskin

//! 左侧会话栏：常驻，默认展开；收起时只剩状态点窄条。
//! 窄窗（≤ `NARROW_WINDOW`）只在渲染时收起，不改写偏好。

use super::*;
use crate::settings::RailState;

pub(super) const RAIL_WIDTH: f32 = 200.;
pub(super) const RAIL_COLLAPSED_WIDTH: f32 = 28.;
pub(super) const NARROW_WINDOW: f32 = 1080.;

impl SiskinApp {
    /// 本帧会话栏是否收起：偏好收起或窗口过窄。
    pub(super) fn rail_collapsed(&self, viewport_width: f32) -> bool {
        self.settings.rail == RailState::Collapsed || viewport_width <= NARROW_WINDOW
    }

    pub(super) fn rail_width(&self, viewport_width: f32) -> f32 {
        if self.rail_collapsed(viewport_width) {
            RAIL_COLLAPSED_WIDTH
        } else {
            RAIL_WIDTH
        }
    }

    /// `Ctrl+Shift+B`：切换展开 / 收起并落盘。
    pub(crate) fn toggle_rail(&mut self) {
        self.settings.rail = self.settings.rail.toggled();
        self.commit_settings();
    }

    pub(super) fn session_rail(
        &self,
        collapsed: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let rows: Vec<Stateful<Div>> = self
            .sessions
            .iter()
            .map(|(index, session)| self.rail_row(index, session, collapsed, p, cx))
            .collect();
        div()
            .id("session-rail")
            .debug_selector(|| "session-rail".into())
            .w(px(if collapsed {
                RAIL_COLLAPSED_WIDTH
            } else {
                RAIL_WIDTH
            }))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .py(px(6.))
            .px(px(if collapsed { 4. } else { 6. }))
            .overflow_y_scroll()
            .bg(rgba(self.settings.glass_surface(p.window, p.dark)))
            .border_r_1()
            .border_color(rgb(p.hairline))
            .children(rows)
    }

    fn rail_row(
        &self,
        index: usize,
        session: &crate::app::Session,
        collapsed: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = index == self.active_index();
        let row = div()
            .id(("rail-row", index))
            .debug_selector(move || format!("rail-row-{index}"))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(4.))
            .cursor_pointer()
            .when(active, |row| row.bg(rgb(p.border)))
            .hover(|style| style.bg(rgb(p.hairline)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.select_session(index);
                cx.notify();
            }))
            .child(Self::status_dot(session, p));
        if collapsed {
            return row.h(px(20.)).justify_center();
        }
        let directory = session
            .directory
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        row.px(px(8.)).py(px(4.)).child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(
                    label(
                        session.display_title(),
                        if active { p.ink } else { p.muted },
                    )
                    .text_size(px(12.))
                    .truncate(),
                )
                .when(!directory.is_empty(), |col| {
                    col.child(
                        detail(directory, p)
                            .font_family(self.mono.clone())
                            .text_size(px(10.))
                            .truncate(),
                    )
                }),
        )
    }
}
