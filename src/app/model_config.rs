// @Time    : 2026/11/16
// @Author  : fzf
// @FileName: model_config.rs
// @Software: Siskin

//! 模型配置对话框的会话内状态与操作。保存只写入 `session_model`
//! 草稿；凭据持久化与连接测试要等 runtime 阶段接入安全存储与网络层。

use super::SiskinApp;
use crate::domain::model_config::{
    MODEL_FIELD_COUNT, ModelConfigDraft, ModelConnectionKind, ModelNotice,
};

pub(crate) struct ModelConfigDialog {
    pub draft: ModelConfigDraft,
    pub focused: usize,
    pub notice: ModelNotice,
}

impl SiskinApp {
    pub(crate) fn open_model_config(&mut self) {
        self.color_edit = None;
        self.font_picker = None;
        self.tab_rename = None;
        self.model_config_dialog = Some(ModelConfigDialog {
            draft: self
                .session_model
                .as_ref()
                .map(ModelConfigDraft::from_saved)
                .unwrap_or_default(),
            focused: 0,
            notice: ModelNotice::Guidance,
        });
        self.request_focus = true;
    }

    pub(crate) fn close_model_config(&mut self) {
        self.model_config_dialog = None;
        self.request_focus = true;
    }

    pub(crate) fn focus_model_field(&mut self, index: usize) {
        if let Some(dialog) = self.model_config_dialog.as_mut() {
            dialog.focused = index.min(MODEL_FIELD_COUNT - 1);
        }
    }

    /// Tab / Enter 在三个字段间循环；焦点即 `editor()` 路由的编辑对象。
    pub(crate) fn cycle_model_field(&mut self, backward: bool) {
        if let Some(dialog) = self.model_config_dialog.as_mut() {
            dialog.focused = if backward {
                (dialog.focused + MODEL_FIELD_COUNT - 1) % MODEL_FIELD_COUNT
            } else {
                (dialog.focused + 1) % MODEL_FIELD_COUNT
            };
        }
    }

    pub(crate) fn select_model_kind(&mut self, kind: ModelConnectionKind) {
        if let Some(dialog) = self.model_config_dialog.as_mut() {
            dialog.draft.select_kind(kind);
        }
    }

    /// 连接测试需要 runtime 的网络层；当前版本如实拒绝，不发请求。
    pub(crate) fn test_model_connection(&mut self) {
        let Some(dialog) = self.model_config_dialog.as_mut() else {
            return;
        };
        if !dialog.draft.is_complete() {
            dialog.notice = ModelNotice::Blocked(
                "填写 Base URL、模型 ID 和 API Key 后才能测试连接。".to_string(),
            );
        } else {
            dialog.notice = ModelNotice::Blocked(
                "连接测试需要 Siskin Agent runtime 的网络层，当前版本不会发出请求。".to_string(),
            );
        }
    }

    /// 保存仅写入会话内草稿，API Key 不随快照离开对话框。
    pub(crate) fn save_model_config(&mut self) {
        let saved = self
            .model_config_dialog
            .as_ref()
            .and_then(|dialog| dialog.draft.saved());
        match saved {
            Some(config) => {
                self.session_model = Some(config);
                self.close_model_config();
            }
            None => {
                if let Some(dialog) = self.model_config_dialog.as_mut() {
                    dialog.notice =
                        ModelNotice::Blocked("请先填写 Base URL、模型 ID 和 API Key。".to_string());
                }
            }
        }
    }
}
