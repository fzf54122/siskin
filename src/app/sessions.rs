// @Time    : 2026/12/9 05:41
// @Author  : fzf
// @FileName: sessions.rs
// @Software: Siskin

//! 会话集合：保证至少一个会话，active 始终有效。从 `session.rs` 搬出，逻辑未改。

use super::session::Session;

/// 会话集合。保证至少有一个会话，active 始终指向有效下标。
/// `items` / `active` 对 crate 内开放：标签拖拽换位（`tab_ops.rs`）
/// 需要按 id 重算 active，`session.rs` 已到 400 行上限，不再往里加方法。
pub(crate) struct Sessions {
    pub(crate) items: Vec<Session>,
    pub(crate) active: usize,
    next_id: u64,
}

impl Sessions {
    pub(crate) fn new(first: Session) -> Self {
        let next_id = first.id + 1;
        Self {
            items: vec![first],
            active: 0,
            next_id,
        }
    }

    pub(crate) fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    pub(crate) fn active_index(&self) -> usize {
        self.active
    }

    pub(crate) fn active(&self) -> &Session {
        &self.items[self.active]
    }

    pub(crate) fn active_mut(&mut self) -> &mut Session {
        &mut self.items[self.active]
    }

    /// 按 id 取可变会话；id 不在仓储里时退回活动标签。
    /// 下标先经 `position` 校验，再直接索引 `items`：两支是同一处
    /// 索引的不同下标，借用检查能证明它们互斥；方法调用版的
    /// `get_mut` / `active_mut` 条件重借用在 NLL 下证不出来。
    pub(crate) fn focused_mut(&mut self, id: u64) -> &mut Session {
        let index = self.position(id).unwrap_or(self.active);
        if index < self.items.len() {
            &mut self.items[index]
        } else {
            &mut self.items[self.active]
        }
    }

    pub(crate) fn get(&self, index: usize) -> Option<&Session> {
        self.items.get(index)
    }

    pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut Session> {
        self.items.get_mut(index)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (usize, &Session)> {
        self.items.iter().enumerate()
    }

    pub(crate) fn position(&self, id: u64) -> Option<usize> {
        self.items.iter().position(|session| session.id == id)
    }

    pub(crate) fn select(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.active = index;
        self.clear_active_unread();
        true
    }

    pub(crate) fn add(&mut self, session: Session) -> usize {
        self.items.push(session);
        self.active = self.items.len() - 1;
        self.clear_active_unread();
        self.active
    }

    /// 最后一个会话由应用关闭窗口处理，不在仓储里重新派生进程。
    pub(crate) fn close(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        if self.items.len() == 1 {
            return false;
        }
        self.items.remove(index);
        if index < self.active {
            self.active -= 1;
        }
        self.active = self.active.min(self.items.len() - 1);
        self.clear_active_unread();
        true
    }

    pub(crate) fn cycle(&mut self, forward: bool) {
        let len = self.items.len();
        if len == 0 {
            return;
        }
        self.active = if forward {
            (self.active + 1) % len
        } else {
            (self.active + len - 1) % len
        };
        self.clear_active_unread();
    }

    /// 当前会话即已查看：清掉它的未读和失败提示标记。
    fn clear_active_unread(&mut self) {
        if let Some(session) = self.items.get_mut(self.active) {
            session.attention.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::shell_spec::ShellKind;

    fn sessions(count: usize) -> Sessions {
        let mut set = Sessions::new(Session::starting(0, "第一个", ShellKind::Zsh));
        for index in 1..count {
            let id = set.next_id();
            set.add(Session::starting(
                id,
                format!("会话 {index}"),
                ShellKind::Zsh,
            ));
        }
        set
    }

    #[test]
    fn cycling_wraps_in_both_directions() {
        let mut set = sessions(3);
        set.select(0);
        set.cycle(false);
        assert_eq!(set.active_index(), 2);
        set.cycle(true);
        assert_eq!(set.active_index(), 0);
        assert!(!set.select(9));
    }
}
