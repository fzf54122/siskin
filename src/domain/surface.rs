// @Time    : 2026/12/8 08:41
// @Author  : fzf
// @FileName: surface.rs
// @Software: Siskin

//! 终端之外的临时层。终端是唯一常驻内容；同一时刻最多一个浮层加一个抽屉。
//! `escape` 的消费顺序是浮层 → 抽屉 → 终端，未消费的 `Esc` 必须透传给 PTY，
//! 否则 vim 之类的全屏程序会收不到 `Esc`。

/// 指令层的输入模式，对应查询前缀。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayerMode {
    /// `>`：动作。
    Actions,
    /// `@`：会话、标签和分屏。
    Sessions,
    /// `/`：搜索终端回滚。
    Scrollback,
    /// `:`：设置项直达。
    Settings,
    /// `?`：自然语言转命令（只填入，不执行）。
    Ask,
}

impl LayerMode {
    pub(crate) fn prefix(self) -> char {
        match self {
            Self::Actions => '>',
            Self::Sessions => '@',
            Self::Scrollback => '/',
            Self::Settings => ':',
            Self::Ask => '?',
        }
    }

    /// 按查询首字符识别模式；没有前缀时按动作处理。
    pub(crate) fn from_query(query: &str) -> (Self, &str) {
        let mut chars = query.chars();
        let mode = match chars.next() {
            Some('>') => Self::Actions,
            Some('@') => Self::Sessions,
            Some('/') => Self::Scrollback,
            Some(':') => Self::Settings,
            Some('?') => Self::Ask,
            _ => return (Self::Actions, query),
        };
        (mode, chars.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Overlay {
    Command(LayerMode),
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drawer {
    Changes,
    Commands,
    Perch,
    /// 代理：仅在扫到 Agent CLI 时可打开。
    Agents,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Surface {
    overlay: Option<Overlay>,
    drawer: Option<Drawer>,
}

impl Surface {
    pub(crate) fn overlay(self) -> Option<Overlay> {
        self.overlay
    }

    pub(crate) fn drawer(self) -> Option<Drawer> {
        self.drawer
    }

    /// 键盘输入是否该落到终端。
    pub(crate) fn terminal_has_focus(self) -> bool {
        self.overlay.is_none()
    }

    /// 打开浮层会替换已有浮层，抽屉保持不变。
    pub(crate) fn with_overlay(self, overlay: Overlay) -> Self {
        Self {
            overlay: Some(overlay),
            ..self
        }
    }

    pub(crate) fn without_overlay(self) -> Self {
        Self {
            overlay: None,
            ..self
        }
    }

    /// 同一抽屉再按一次即关闭；不同抽屉直接替换。
    pub(crate) fn toggle_drawer(self, drawer: Drawer) -> Self {
        let next = (self.drawer != Some(drawer)).then_some(drawer);
        Self {
            drawer: next,
            ..self
        }
    }

    /// 返回新状态与是否消费了这次 `Esc`。
    pub(crate) fn escape(self) -> (Self, bool) {
        if self.overlay.is_some() {
            return (self.without_overlay(), true);
        }
        if self.drawer.is_some() {
            return (
                Self {
                    drawer: None,
                    ..self
                },
                true,
            );
        }
        (self, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_closes_overlay_before_drawer() {
        let surface = Surface::default()
            .toggle_drawer(Drawer::Changes)
            .with_overlay(Overlay::Settings);
        let (surface, consumed) = surface.escape();
        assert!(consumed);
        assert_eq!(surface.overlay(), None);
        assert_eq!(surface.drawer(), Some(Drawer::Changes));
        let (surface, consumed) = surface.escape();
        assert!(consumed);
        assert_eq!(surface, Surface::default());
    }

    #[test]
    fn escape_passes_through_when_nothing_open() {
        let (surface, consumed) = Surface::default().escape();
        assert!(!consumed);
        assert!(surface.terminal_has_focus());
    }

    #[test]
    fn overlays_are_mutually_exclusive() {
        let surface = Surface::default()
            .with_overlay(Overlay::Command(LayerMode::Actions))
            .with_overlay(Overlay::Settings);
        assert_eq!(surface.overlay(), Some(Overlay::Settings));
        assert!(!surface.terminal_has_focus());
    }

    #[test]
    fn drawer_toggle_replaces_or_closes() {
        let surface = Surface::default().toggle_drawer(Drawer::Changes);
        let surface = surface.toggle_drawer(Drawer::Perch);
        assert_eq!(surface.drawer(), Some(Drawer::Perch));
        assert_eq!(surface.toggle_drawer(Drawer::Perch).drawer(), None);
    }

    #[test]
    fn drawer_keeps_terminal_focus() {
        let surface = Surface::default().toggle_drawer(Drawer::Commands);
        assert!(surface.terminal_has_focus());
    }

    #[test]
    fn query_prefix_selects_mode() {
        assert_eq!(
            LayerMode::from_query("@main"),
            (LayerMode::Sessions, "main")
        );
        assert_eq!(
            LayerMode::from_query("/err"),
            (LayerMode::Scrollback, "err")
        );
        assert_eq!(
            LayerMode::from_query(":font 14"),
            (LayerMode::Settings, "font 14")
        );
        assert_eq!(
            LayerMode::from_query("?找大文件"),
            (LayerMode::Ask, "找大文件")
        );
        assert_eq!(
            LayerMode::from_query("split"),
            (LayerMode::Actions, "split")
        );
        for mode in [
            LayerMode::Actions,
            LayerMode::Sessions,
            LayerMode::Scrollback,
            LayerMode::Settings,
            LayerMode::Ask,
        ] {
            let query = format!("{}x", mode.prefix());
            assert_eq!(LayerMode::from_query(&query).0, mode);
        }
    }
}
