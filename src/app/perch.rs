use super::{Session, SiskinApp};

#[derive(Clone, Copy)]
pub(crate) enum Source {
    Directory,
    Command,
    Selection,
}

impl Source {
    pub(crate) const ALL: [Self; 3] = [Self::Directory, Self::Command, Self::Selection];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Directory => "工作目录",
            Self::Command => "最近完成的命令",
            Self::Selection => "终端选区",
        }
    }
}

#[derive(Default)]
pub(crate) struct Clippings {
    directory: Option<String>,
    command: Option<String>,
    selection: Option<String>,
}

impl Clippings {
    pub(crate) fn get(&self, source: Source) -> Option<&str> {
        match source {
            Source::Directory => self.directory.as_deref(),
            Source::Command => self.command.as_deref(),
            Source::Selection => self.selection.as_deref(),
        }
    }

    pub(crate) fn summary(&self) -> Option<String> {
        let items: Vec<_> = Source::ALL
            .into_iter()
            .filter_map(|s| self.get(s).map(|value| format!("{}：{}", s.title(), value)))
            .collect();
        (!items.is_empty()).then(|| items.join("\n"))
    }
}

impl Session {
    pub(crate) fn clipping_source(&self, source: Source) -> Option<&str> {
        match source {
            Source::Directory => self.directory.as_deref()?.to_str(),
            Source::Command => self.shell_marks.last_span()?.text.as_deref(),
            Source::Selection => None,
        }
    }

    pub(crate) fn toggle_clipping(&mut self, source: Source) {
        let next = if self.perch.get(source).is_some() {
            None
        } else {
            self.clipping_source(source).map(str::to_owned)
        };
        match source {
            Source::Directory => self.perch.directory = next,
            Source::Command => self.perch.command = next,
            Source::Selection => self.perch.selection = next,
        }
    }
}

impl SiskinApp {
    pub(crate) fn can_capture_perch_selection(&self) -> bool {
        self.drag.is_none()
            && self.session().perch.selection.is_none()
            && self.session().pty().is_some_and(|pty| pty.has_selection())
    }

    pub(crate) fn capture_perch_selection(&mut self) {
        if !self.can_capture_perch_selection() {
            return;
        }
        if let Some(text) = self.copy_selection_text() {
            self.session_mut().perch.selection = Some(text);
            self.open_drawer(crate::domain::surface::Drawer::Perch);
        }
    }
}
