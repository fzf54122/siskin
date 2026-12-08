// @Time    : 2026/11/16
// @Author  : fzf
// @FileName: model_dialog.rs
// @Software: Siskin

//! Siskin Agent 的模型配置弹层：连接类型、Base URL、模型 ID 与
//! API Key 的会话内草稿。保存只更新会话状态，不落盘、不发请求。

use super::*;
use crate::domain::model_config::{ModelConnectionKind, ModelNotice};

impl SiskinApp {
    /// 「模型依赖」一整行：左侧文案随会话内配置变化，右侧是入口按钮。
    pub(super) fn model_dependency_row(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .min_h(px(72.))
            .py(px(18.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(24.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(label(self.model_row_title(), p.ink).text_size(px(13.)))
                    .child(
                        detail(self.model_row_note(), p)
                            .text_size(px(11.))
                            .mt(px(5.)),
                    ),
            )
            .child(self.model_row_control(p, cx))
    }

    fn model_row_title(&self) -> String {
        match &self.session_model {
            Some(saved) => saved.model_id.clone(),
            None => "推理模型".to_string(),
        }
    }

    fn model_row_note(&self) -> String {
        match &self.session_model {
            Some(saved) => format!(
                "{} · {} · 会话内草稿，未持久化",
                saved.kind.label(),
                saved.base_url
            ),
            None => "配置 endpoint、认证方式和模型标识后，Siskin Agent 才能创建任务。凭据持久化与连接测试会在 runtime 实现阶段接入。".to_string(),
        }
    }

    fn model_row_control(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let title = if self.session_model.is_some() {
            "编辑模型"
        } else {
            "配置模型"
        };
        div()
            .id("model-row-control")
            .debug_selector(|| "model-row-control".into())
            .relative()
            .w(px(240.))
            .flex_shrink_0()
            .child(
                action("siskin-model-configure", title, p, cx, |app| {
                    app.open_model_config();
                })
                .h(px(33.))
                .w_full(),
            )
            .when(self.model_config_dialog.is_some(), |view| {
                view.child(gpui::deferred(self.model_config_popover(p, cx)).with_priority(1))
            })
    }

    fn model_config_popover(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let notice = match self.model_config_dialog.as_ref() {
            Some(dialog) => dialog.notice.clone(),
            None => ModelNotice::Guidance,
        };
        let notice_color = if notice.is_blocked() { p.warn } else { p.muted };
        div()
            .id("model-config-popover")
            .debug_selector(|| "model-config-popover".into())
            .absolute()
            .top(px(38.))
            .left(px(0.))
            .w(px(300.))
            .border_1()
            .border_color(rgb(p.border))
            .rounded(px(3.))
            .bg(rgb(p.window))
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                label("配置 Siskin Agent 模型", p.ink)
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(
                detail(
                    "模型是 Siskin Agent 的推理依赖；Agent 仍独立持有任务、上下文、工具与权限。",
                    p,
                )
                .text_size(px(10.))
                .line_height(px(15.)),
            )
            .child(self.model_kind_selector(p, cx))
            .child(self.model_field_row(0, "Base URL", "model-base-url", "", p, cx))
            .child(self.model_field_row(1, "模型 ID", "model-id", "例如 gpt-4.1-mini", p, cx))
            .child(self.model_field_row(
                2,
                "API Key",
                "model-api-key",
                "不写入配置文件或任务记录",
                p,
                cx,
            ))
            .child(
                div()
                    .id("model-config-actions")
                    .debug_selector(|| "model-config-actions".into())
                    .flex()
                    .gap(px(8.))
                    .child(action(
                        "model-test-connection",
                        "测试连接",
                        p,
                        cx,
                        |app| {
                            app.test_model_connection();
                        },
                    ))
                    .child(action("model-save-config", "保存配置", p, cx, |app| {
                        app.save_model_config();
                    })),
            )
            .child(
                label(notice.message(), notice_color)
                    .text_size(px(10.))
                    .line_height(px(15.)),
            )
    }

    fn model_kind_selector(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self
            .model_config_dialog
            .as_ref()
            .map(|dialog| dialog.draft.kind);
        div()
            .id("model-kind-selector")
            .debug_selector(|| "model-kind-selector".into())
            .flex()
            .gap(px(4.))
            .children(
                ModelConnectionKind::ALL
                    .iter()
                    .enumerate()
                    .map(|(index, kind)| {
                        let active = selected == Some(*kind);
                        div()
                            .id(("model-kind", index))
                            .debug_selector(move || format!("model-kind-{index}"))
                            .flex_1()
                            .h(px(26.))
                            .rounded(px(3.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(10.))
                            .cursor_pointer()
                            .bg(rgb(if active { p.accent } else { p.sidebar }))
                            .text_color(rgb(if active { p.window } else { p.muted }))
                            .hover(|style| style.bg(rgb(if active { p.accent } else { p.tint })))
                            .on_click(cx.listener(move |app, _, _, cx| {
                                app.select_model_kind(*kind);
                                cx.notify();
                            }))
                            .child(kind.label())
                    }),
            )
    }

    fn model_field_row(
        &self,
        index: usize,
        title: &'static str,
        id: &'static str,
        placeholder: &'static str,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let dialog = self.model_config_dialog.as_ref();
        let focused = dialog.map_or(0, |dialog| dialog.focused);
        let text = dialog
            .and_then(|dialog| dialog.draft.field(index))
            .map(|edit| edit.text.clone())
            .unwrap_or_default();
        div()
            .id(("model-field", index))
            .debug_selector(move || format!("{id}-row"))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(label(title, p.muted).text_size(px(10.)))
            .child(
                div()
                    .h(px(31.))
                    .w_full()
                    .flex()
                    .items_center()
                    .rounded(px(3.))
                    .border_1()
                    .border_color(rgb(if focused == index { p.accent } else { p.border }))
                    .px(px(7.))
                    .when(focused == index, |view| {
                        view.child(self.edit_field(id, p, cx))
                    })
                    .when(focused != index, |view| {
                        view.child(self.model_field_view(index, &text, placeholder, p, cx))
                    }),
            )
    }

    /// 落焦字段：API Key 打点遮蔽，空字段显示占位提示，点击即聚焦。
    fn model_field_view(
        &self,
        index: usize,
        text: &str,
        placeholder: &str,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let shown = if index == 2 && !text.is_empty() {
            "•".repeat(text.chars().count())
        } else {
            text.to_string()
        };
        let color = if text.is_empty() { p.faint_text } else { p.ink };
        div()
            .id(("model-field-view", index))
            .debug_selector(move || format!("model-field-view-{index}"))
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _: &gpui::MouseDownEvent, window, cx| {
                    app.focus_model_field(index);
                    app.focus.focus(window, cx);
                    cx.notify();
                    cx.stop_propagation();
                }),
            )
            .child(
                label(if text.is_empty() { placeholder } else { &shown }, color)
                    .text_size(px(12.))
                    .truncate(),
            )
    }
}
