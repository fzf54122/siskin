//! Pure visibility state for the optional workspace Inspector.
//!
//! The terminal canvas remains primary. An Inspector has exactly one selected
//! tab when it is open, so Assistant, Tasks, and Changes cannot compete for
//! the same right-side space.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InspectorTab {
    Assistant,
    Tasks,
    Changes,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WorkspaceUi {
    inspector: Option<InspectorTab>,
}

impl WorkspaceUi {
    pub(crate) fn inspector_tab(self) -> Option<InspectorTab> {
        self.inspector
    }

    pub(crate) fn open_inspector(&mut self, tab: InspectorTab) {
        self.inspector = Some(tab);
    }

    pub(crate) fn close_inspector(&mut self) {
        self.inspector = None;
    }

    pub(crate) fn toggle_assistant(&mut self) {
        self.inspector = match self.inspector {
            Some(_) => None,
            None => Some(InspectorTab::Assistant),
        };
    }
}
