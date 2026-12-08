use super::*;

pub(super) struct AssistantPanel;

impl AssistantPanel {
    pub(super) fn render(
        app: &SiskinApp,
        p: &Palette,
        cx: &mut Context<SiskinApp>,
    ) -> gpui::AnyElement {
        div()
            .id("assistant-panel")
            .debug_selector(|| "assistant-panel".into())
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(label("Siskin Agent", p.ink).font_weight(FontWeight::MEDIUM))
            .child(detail(
                format!("{} · 运行时未接入", app.siskin_agent.label()),
                p,
            ))
            .child(action(
                "assistant-perch",
                "打开栖木 · 本地上下文夹",
                p,
                cx,
                |app| {
                    app.dispatch(crate::domain::Action::OpenSiskinAgent);
                },
            ))
            .into_any_element()
    }
}
