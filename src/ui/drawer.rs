// @Time    : 2026/12/8 09:10
// @Author  : fzf
// @FileName: drawer.rs
// @Software: Siskin

//! 右侧抽屉：变更（只读 diff）· 命令（OSC 133）· 栖木（选区片段）。
//! 抽屉不抢键盘焦点，终端照常输入；`Esc` 在没有浮层时先关抽屉。

use super::*;
use crate::domain::Action;
use crate::domain::surface::Drawer;

pub(super) const DRAWER_WIDTH: f32 = 360.;

impl SiskinApp {
    pub(super) fn drawer(
        &self,
        drawer: Drawer,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let title = match drawer {
            Drawer::Changes => "变更",
            Drawer::Commands => "命令",
            Drawer::Perch => "栖木",
            Drawer::Agents => "代理",
        };
        let body = match drawer {
            Drawer::Changes => self.changes_view(p, cx),
            Drawer::Commands => self.commands_view(p, cx).into_any_element(),
            Drawer::Perch => self.perch_page(p, cx).into_any_element(),
            Drawer::Agents => self.agents_view(p, cx).into_any_element(),
        };
        div()
            .id("drawer")
            .debug_selector(|| "drawer".into())
            .w(px(DRAWER_WIDTH))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(p.window))
            .border_l_1()
            .border_color(rgb(p.hairline))
            .child(
                div()
                    .h(px(32.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px(px(12.))
                    .border_b_1()
                    .border_color(rgb(p.hairline))
                    .gap(px(6.))
                    .child(chrome_icon(
                        match drawer {
                            Drawer::Changes => ChromeIcon::Folder,
                            Drawer::Commands => ChromeIcon::List,
                            Drawer::Perch => ChromeIcon::Perch,
                            Drawer::Agents => ChromeIcon::List,
                        },
                        p.muted,
                    ))
                    .child(
                        label(title, p.ink)
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(div().flex_1())
                    .child(with_hint(
                        chrome_action("drawer-close", "×", p, cx, move |app| {
                            app.toggle_drawer(drawer)
                        })
                        .h(px(22.)),
                        "关闭抽屉 · Esc",
                        p,
                    )),
            )
            .child(div().flex_1().min_h_0().flex().flex_col().child(body))
    }

    fn commands_view(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("commands-drawer")
            .debug_selector(|| "commands-drawer".into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .child(chrome_action(
                        "command-prev",
                        "上一条命令",
                        p,
                        cx,
                        |app| {
                            app.dispatch(Action::PreviousCommand);
                        },
                    ))
                    .child(chrome_action(
                        "command-next",
                        "下一条命令",
                        p,
                        cx,
                        |app| {
                            app.dispatch(Action::NextCommand);
                        },
                    )),
            )
            .child(detail(
                "命令记录来自 shell 的 OSC 133 标记；未启用 shell 集成时为空。",
                p,
            ))
    }

    /// 每个跑着 Agent CLI 的会话一张卡片：名称、会话、工作目录。
    fn agents_view(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut list = div()
            .id("agents-drawer")
            .debug_selector(|| "agents-drawer".into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.));
        list = if self.prompt_edit.is_some() {
            list.child(
                div()
                    .flex()
                    .child(self.edit_field("agent-prompt-input", p, cx)),
            )
        } else {
            list.child(div().flex().child(chrome_action(
                "agent-queue-add",
                "加入队列",
                p,
                cx,
                |app| app.begin_prompt_edit(),
            )))
        };
        if self.preview_port().is_some() {
            list = list.child(div().flex().child(chrome_action(
                "agent-preview-open",
                "打开预览",
                p,
                cx,
                |app| app.open_agent_preview(),
            )));
        }
        for (id, agent) in &self.agents {
            if let Some(card) = self.agent_card(*id, agent, p) {
                list = list.child(card);
            }
        }
        list
    }

    /// 单张代理卡片；会话已关闭时不画。
    fn agent_card(&self, id: u64, agent: &str, p: &Palette) -> Option<Div> {
        let session = self
            .sessions
            .position(id)
            .and_then(|i| self.sessions.get(i))?;
        let dir = session
            .pty()
            .and_then(|pty| pty.working_directory())
            .or_else(|| session.directory.clone())
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        let small = |text: String, color: u32| label(text, color).text_size(px(11.));
        Some(
            div()
                .p(px(8.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .border_1()
                .border_color(rgb(p.hairline))
                .rounded(px(6.))
                .child(
                    label(agent.to_string(), p.ink)
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(small(session.title.to_string(), p.muted))
                .child(detail(dir, p))
                .children(self.agent_stats.get(&id).map(|(files, added, deleted)| {
                    small(format!("{files} 个文件 · +{added} −{deleted}"), p.muted)
                }))
                .children(queue_line(&session.prompt_queue).map(|t| small(t, p.muted)))
                .children(self.agent_prs.get(&id).map(|pr| small(pr_line(pr), p.ink)))
                .children(
                    self.agent_ports
                        .get(&id)
                        .into_iter()
                        .flatten()
                        .map(|port| small(format!("预览 localhost:{port}"), p.muted)),
                ),
        )
    }
}

/// 队列摘要；空队列且无在途时不显示。
fn queue_line(queue: &crate::domain::prompt_queue::PromptQueue) -> Option<String> {
    let waiting = queue.pending().count();
    let flight = if queue.in_flight() {
        " · 发送中"
    } else {
        ""
    };
    (waiting > 0 || queue.in_flight()).then(|| format!("队列 {waiting} 条{flight}"))
}

fn pr_line(pr: &crate::domain::pull_request::PrSummary) -> String {
    let state = if pr.is_draft {
        "草稿"
    } else {
        pr.state.as_str()
    };
    format!("PR #{} · {} · {state}", pr.number, pr.title)
}
