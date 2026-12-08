//! Siskin's own Agent runtime contract.
//!
//! External CLIs are optional Providers. They must never become an implicit
//! backend for Siskin Agent. The runtime owns task lifecycle, context,
//! permissions and tools; a model is only one independently configured
//! inference dependency.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum SiskinAgentState {
    #[default]
    NeedsConfiguration,
}

impl SiskinAgentState {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::NeedsConfiguration => "尚未就绪",
        }
    }
}
