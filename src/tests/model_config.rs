// @Time    : 2026/11/16
// @Author  : fzf
// @FileName: model_config.rs
// @Software: Siskin

//! Siskin Agent 的模型配置草稿：默认值、字段切换、诚实边界与会话内保存。
//! API Key 只留在对话框草稿里；连接测试被如实拒绝，不发请求。

use gpui::{AppContext as _, Entity, TestAppContext};

use super::views::{click, read, redraw, window};
use crate::app::SiskinApp;
use crate::domain::model_config::{ModelConfigDraft, ModelConnectionKind, SavedModelConfig};
use crate::domain::text_edit::TextEdit;

fn app(cx: &mut TestAppContext) -> Entity<SiskinApp> {
    cx.new(SiskinApp::new)
}

fn press(text: &str) -> gpui::Keystroke {
    gpui::Keystroke::parse(text).expect("测试里的按键写法必须合法")
}

#[test]
fn draft_defaults_prefill_the_base_url_and_stay_incomplete() {
    let draft = ModelConfigDraft::default();
    assert_eq!(draft.base_url.text, "https://api.openai.com/v1");
    assert!(!draft.is_complete());
    assert!(draft.saved().is_none());
}

#[test]
fn switching_kind_resets_only_the_default_base_url() {
    let mut draft = ModelConfigDraft::default();
    draft.select_kind(ModelConnectionKind::AnthropicMessages);
    assert_eq!(draft.base_url.text, "https://api.anthropic.com");

    draft.base_url.select_all();
    draft
        .base_url
        .replace(None, "https://proxy.internal/v1", false);
    draft.select_kind(ModelConnectionKind::LocalOpenAiCompatible);
    // 用户改过的地址不被默认值覆盖
    assert_eq!(draft.base_url.text, "https://proxy.internal/v1");
    assert_eq!(draft.kind, ModelConnectionKind::LocalOpenAiCompatible);
}

#[test]
fn complete_drafts_produce_a_session_config() {
    let draft = ModelConfigDraft {
        model_id: TextEdit::new("  gpt-4.1-mini  ".to_string()),
        api_key: TextEdit::new("secret".to_string()),
        ..ModelConfigDraft::default()
    };
    let saved = draft.saved().expect("字段齐全");
    assert_eq!(saved.model_id, "gpt-4.1-mini");
    assert_eq!(saved.base_url, "https://api.openai.com/v1");
    assert_eq!(saved.kind, ModelConnectionKind::OpenAiCompatible);
}

#[test]
fn saved_configs_reopen_as_drafts_with_a_blank_key() {
    let saved = SavedModelConfig {
        kind: ModelConnectionKind::AnthropicMessages,
        base_url: "https://api.anthropic.com".to_string(),
        model_id: "claude-3-5".to_string(),
    };
    let draft = ModelConfigDraft::from_saved(&saved);
    assert_eq!(draft.model_id.text, "claude-3-5");
    assert_eq!(draft.base_url.text, "https://api.anthropic.com");
    assert_eq!(draft.kind, ModelConnectionKind::AnthropicMessages);
    assert!(draft.api_key.text.is_empty());
}

#[gpui::test]
fn model_dialog_keys_edit_cycle_and_save(cx: &mut TestAppContext) {
    let app = app(cx);
    app.update(cx, |app, _| {
        app.open_model_config();
        app.handle_key(&press("x"));
        assert_eq!(
            app.model_config_dialog
                .as_ref()
                .unwrap()
                .draft
                .base_url
                .text,
            "https://api.openai.com/v1x"
        );
        app.handle_key(&press("tab"));
        app.handle_key(&press("m"));
        assert_eq!(
            app.model_config_dialog
                .as_ref()
                .unwrap()
                .draft
                .model_id
                .text,
            "m"
        );
        app.handle_key(&press("tab"));
        app.handle_key(&press("k"));
        // 最后一个字段上回车即保存；字段齐全则写入会话并关闭
        app.handle_key(&press("enter"));
        assert!(app.model_config_dialog.is_none());
        let saved = app.session_model.as_ref().unwrap();
        assert_eq!(saved.model_id, "m");
        assert_eq!(saved.base_url, "https://api.openai.com/v1x");
    });
}

#[gpui::test]
fn escape_closes_the_model_dialog_without_saving(cx: &mut TestAppContext) {
    let app = app(cx);
    app.update(cx, |app, _| {
        app.open_model_config();
        app.handle_key(&press("escape"));
        assert!(app.model_config_dialog.is_none());
        assert!(app.session_model.is_none());
    });
}

#[gpui::test]
fn connection_tests_are_refused_until_the_runtime_exists(cx: &mut TestAppContext) {
    let app = app(cx);
    app.update(cx, |app, _| {
        app.open_model_config();
        app.test_model_connection();
        let notice = app.model_config_dialog.as_ref().unwrap().notice.clone();
        assert!(notice.is_blocked());
        assert!(notice.message().contains("填写"));

        let dialog = app.model_config_dialog.as_mut().unwrap();
        dialog.draft.model_id = TextEdit::new("m".to_string());
        dialog.draft.api_key = TextEdit::new("k".to_string());
        app.test_model_connection();
        let notice = app.model_config_dialog.as_ref().unwrap().notice.clone();
        // 齐全后同样不发请求：网络层属于 runtime 阶段
        assert!(notice.is_blocked());
        assert!(notice.message().contains("不会发出请求"));
    });
}

#[gpui::test]
fn incomplete_saves_are_blocked_in_place(cx: &mut TestAppContext) {
    let app = app(cx);
    app.update(cx, |app, _| {
        app.open_model_config();
        app.save_model_config();
        assert!(app.model_config_dialog.is_some());
        assert!(app.session_model.is_none());
        let notice = app.model_config_dialog.as_ref().unwrap().notice.clone();
        assert!(notice.is_blocked());
    });
}

#[gpui::test]
fn model_config_popover_saves_a_session_draft(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    click(cx, "nav-settings");
    click(cx, "settings-section-3");
    click(cx, "siskin-model-configure");
    assert!(cx.debug_bounds("model-config-popover").is_some());

    // 字段不齐时保存被拦下，弹层保持打开
    click(cx, "model-save-config");
    assert!(cx.debug_bounds("model-config-popover").is_some());

    view.update(cx, |app, _| {
        let dialog = app.model_config_dialog.as_mut().expect("弹层已打开");
        dialog.draft.model_id = TextEdit::new("gpt-4.1-mini".to_string());
        dialog.draft.api_key = TextEdit::new("secret".to_string());
    });
    redraw(cx);
    click(cx, "model-save-config");
    assert!(cx.debug_bounds("model-config-popover").is_none());
    assert_eq!(
        read(&view, cx, |app| app
            .session_model
            .as_ref()
            .map(|saved| saved.model_id.clone())),
        Some("gpt-4.1-mini".to_string())
    );
}

#[gpui::test]
fn kind_selector_clicks_reset_the_default_base_url(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    click(cx, "nav-settings");
    click(cx, "settings-section-3");
    click(cx, "siskin-model-configure");
    click(cx, "model-kind-1");
    assert_eq!(
        read(&view, cx, |app| app
            .model_config_dialog
            .as_ref()
            .map(|dialog| dialog.draft.base_url.text.clone())),
        Some("https://api.anthropic.com".to_string())
    );
}
