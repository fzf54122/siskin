// @Time    : 2026/11/5 16:30
// @Author  : fzf
// @FileName: mod.rs
// @Software: Siskin

//! 纯数据与规则。这一层不能依赖 `gpui`、`zbus`，也不依赖上层模块。

pub(crate) mod action;
pub(crate) mod agent_catalog;
pub(crate) mod agent_entries;
pub(crate) mod agent_runtime;
pub(crate) mod agent_sidebar;
pub(crate) mod ghost;
pub(crate) mod git_changes;
pub(crate) mod key;
pub(crate) mod metrics;
pub(crate) mod model_config;
pub(crate) mod perf;
pub(crate) mod scroll;
pub(crate) mod session;
pub(crate) mod shell_marks;
pub(crate) mod shell_spec;
pub(crate) mod text_edit;
pub(crate) mod workspace_ui;

pub(crate) use action::{Action, ActionEffect};
pub(crate) use metrics::RenderMetrics;
pub(crate) use scroll::ScrollOffset;
pub(crate) use session::{ExitInfo, SessionSpec, SessionState};
pub(crate) use shell_spec::ShellKind;
pub(crate) use workspace_ui::{InspectorTab, WorkspaceUi};
