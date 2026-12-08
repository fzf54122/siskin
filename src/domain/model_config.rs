// @Time    : 2026/11/16
// @Author  : fzf
// @FileName: model_config.rs
// @Software: Siskin

//! Siskin Agent 的模型依赖草稿。模型只是推理依赖，不是 Agent 本身。
//! 这里的一切都停留在会话内：API Key 不落盘、不进任务记录，
//! 也不触发任何网络调用。

use super::text_edit::TextEdit;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ModelConnectionKind {
    #[default]
    OpenAiCompatible,
    AnthropicMessages,
    LocalOpenAiCompatible,
}

impl ModelConnectionKind {
    pub(crate) const ALL: [Self; 3] = [
        Self::OpenAiCompatible,
        Self::AnthropicMessages,
        Self::LocalOpenAiCompatible,
    ];

    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "OpenAI-compatible",
            Self::AnthropicMessages => "Anthropic Messages",
            Self::LocalOpenAiCompatible => "本地模型（OpenAI-compatible）",
        }
    }

    pub(crate) fn default_base_url(&self) -> &'static str {
        match self {
            Self::OpenAiCompatible => "https://api.openai.com/v1",
            Self::AnthropicMessages => "https://api.anthropic.com",
            Self::LocalOpenAiCompatible => "http://localhost:11434/v1",
        }
    }
}

/// 会话内已确认的模型配置。API Key 只留在对话框草稿里，不进快照。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedModelConfig {
    pub kind: ModelConnectionKind,
    pub base_url: String,
    pub model_id: String,
}

/// 对话框底部的一行反馈：默认引导，或被真实边界拦下的说明。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ModelNotice {
    Guidance,
    Blocked(String),
}

impl ModelNotice {
    pub(crate) fn message(&self) -> &str {
        match self {
            Self::Guidance => "连接测试不会附加项目、终端输出或 Agent 任务上下文。",
            Self::Blocked(text) => text,
        }
    }

    pub(crate) fn is_blocked(&self) -> bool {
        matches!(self, Self::Blocked(_))
    }
}

pub(crate) const MODEL_FIELD_COUNT: usize = 3;

/// 构造无选区的字段编辑：`TextEdit::new` 自带全选，
/// 模型草稿不希望第一个按键清掉预填值。
fn field_edit(text: String) -> TextEdit {
    let mut edit = TextEdit::new(text);
    edit.anchor = edit.cursor;
    edit
}

/// 三段可编辑字段：Base URL、模型 ID、API Key。
#[derive(Clone, Debug)]
pub(crate) struct ModelConfigDraft {
    pub kind: ModelConnectionKind,
    pub base_url: TextEdit,
    pub model_id: TextEdit,
    pub api_key: TextEdit,
}

impl Default for ModelConfigDraft {
    fn default() -> Self {
        Self {
            kind: ModelConnectionKind::default(),
            base_url: field_edit(
                ModelConnectionKind::default()
                    .default_base_url()
                    .to_string(),
            ),
            model_id: TextEdit::default(),
            api_key: TextEdit::default(),
        }
    }
}

impl ModelConfigDraft {
    pub(crate) fn from_saved(saved: &SavedModelConfig) -> Self {
        Self {
            kind: saved.kind,
            base_url: field_edit(saved.base_url.clone()),
            model_id: field_edit(saved.model_id.clone()),
            api_key: TextEdit::default(),
        }
    }

    pub(crate) fn field(&self, index: usize) -> Option<&TextEdit> {
        match index {
            0 => Some(&self.base_url),
            1 => Some(&self.model_id),
            2 => Some(&self.api_key),
            _ => None,
        }
    }

    pub(crate) fn field_mut(&mut self, index: usize) -> Option<&mut TextEdit> {
        match index {
            0 => Some(&mut self.base_url),
            1 => Some(&mut self.model_id),
            2 => Some(&mut self.api_key),
            _ => None,
        }
    }

    /// 换连接类型只重置默认 Base URL；用户改过的地址保留。
    pub(crate) fn select_kind(&mut self, kind: ModelConnectionKind) {
        if self.base_url.text.trim().is_empty()
            || self.base_url.text.trim() == self.kind.default_base_url()
        {
            self.base_url = field_edit(kind.default_base_url().to_string());
        }
        self.kind = kind;
    }

    fn ready(edit: &TextEdit) -> bool {
        !edit.text.trim().is_empty()
    }

    pub(crate) fn is_complete(&self) -> bool {
        Self::ready(&self.base_url) && Self::ready(&self.model_id) && Self::ready(&self.api_key)
    }

    /// 字段齐全才产出会话内配置；否则返回 `None`。
    pub(crate) fn saved(&self) -> Option<SavedModelConfig> {
        if !self.is_complete() {
            return None;
        }
        Some(SavedModelConfig {
            kind: self.kind,
            base_url: self.base_url.text.trim().to_string(),
            model_id: self.model_id.text.trim().to_string(),
        })
    }
}
