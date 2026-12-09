// @Time    : 2026/12/9 05:36
// @Author  : fzf
// @FileName: attention.rs
// @Software: Siskin

//! 会话的提示状态：后台未读与后台命令失败。只有非当前会话才会被标记，
//! 切到该会话即视为已查看，两者一并清除。失败优先于未读。

/// 标题条与会话栏上要画的提示点。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AttentionDot {
    /// 后台命令以非 0 退出码结束，红点。
    Failed,
    /// 后台有新输出，强调色点。
    Unread,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Attention {
    unread: bool,
    failed: bool,
}

impl Attention {
    /// 会话有新输出。当前会话正被查看，不标未读。
    pub(crate) fn on_output(&mut self, is_active: bool) {
        if !is_active {
            self.unread = true;
        }
    }

    /// OSC 133 命令结束。缺码不是失败，只是不清楚。
    pub(crate) fn on_command_end(&mut self, is_active: bool, exit_code: Option<i32>) {
        if !is_active && exit_code.is_some_and(|code| code != 0) {
            self.failed = true;
        }
    }

    /// 切到该会话：已查看。
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    #[cfg(test)]
    pub(crate) fn unread(self) -> bool {
        self.unread
    }

    #[cfg(test)]
    pub(crate) fn failed(self) -> bool {
        self.failed
    }

    /// 应画的点；失败优先于未读，都没有时不画。
    pub(crate) fn dot(self) -> Option<AttentionDot> {
        if self.failed {
            Some(AttentionDot::Failed)
        } else if self.unread {
            Some(AttentionDot::Unread)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_session_output_is_not_unread() {
        let mut a = Attention::default();
        a.on_output(true);
        assert_eq!(a.dot(), None);
    }

    #[test]
    fn background_output_marks_unread() {
        let mut a = Attention::default();
        a.on_output(false);
        assert!(a.unread());
        assert_eq!(a.dot(), Some(AttentionDot::Unread));
    }

    #[test]
    fn background_nonzero_exit_marks_failed() {
        let mut a = Attention::default();
        a.on_command_end(false, Some(2));
        assert!(a.failed());
        assert_eq!(a.dot(), Some(AttentionDot::Failed));
    }

    #[test]
    fn zero_or_missing_exit_is_not_failed() {
        let mut a = Attention::default();
        a.on_command_end(false, Some(0));
        a.on_command_end(false, None);
        assert!(!a.failed(), "缺码不是失败，只是不清楚");
    }

    #[test]
    fn active_session_failure_is_not_flagged() {
        let mut a = Attention::default();
        a.on_command_end(true, Some(1));
        assert_eq!(a.dot(), None);
    }

    #[test]
    fn failed_takes_priority_over_unread() {
        let mut a = Attention::default();
        a.on_output(false);
        a.on_command_end(false, Some(1));
        assert_eq!(a.dot(), Some(AttentionDot::Failed));
    }

    #[test]
    fn clear_resets_both_flags() {
        let mut a = Attention::default();
        a.on_output(false);
        a.on_command_end(false, Some(1));
        a.clear();
        assert!(!a.unread() && !a.failed());
        assert_eq!(a.dot(), None);
    }
}
