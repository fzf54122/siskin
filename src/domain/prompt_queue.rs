// @Time    : 2026/12/9 04:38
// @Author  : fzf
// @FileName: prompt_queue.rs
// @Software: Siskin

//! Prompt Queue 纯状态机：按序给代理会话发提示。上一条结束的判据：
//! OSC 133 `D` 标记，或「发出后有过输出且已静默 `IDLE`」。发出后从未
//! 有输出不算结束——代理可能还在思考，宁可等也不误发。时间由调用方传入。

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub(crate) const IDLE: Duration = Duration::from_secs(3);

#[derive(Debug, Default)]
pub(crate) struct PromptQueue {
    items: VecDeque<String>,
    /// 在途提示的发出时刻；`None` 表示可以发下一条。
    sent_at: Option<Instant>,
}

impl PromptQueue {
    pub(crate) fn push(&mut self, prompt: String) {
        let prompt = prompt.trim().to_string();
        if !prompt.is_empty() {
            self.items.push_back(prompt);
        }
    }

    pub(crate) fn pending(&self) -> impl Iterator<Item = &str> {
        self.items.iter().map(String::as_str)
    }

    pub(crate) fn in_flight(&self) -> bool {
        self.sent_at.is_some()
    }

    /// OSC 133 `D`：上一条明确结束。
    pub(crate) fn on_command_end(&mut self) {
        self.sent_at = None;
    }

    /// 返回此刻该写进 PTY 的下一条提示（已出队）。
    pub(crate) fn poll(&mut self, now: Instant, last_output: Option<Instant>) -> Option<String> {
        if let Some(sent) = self.sent_at {
            let idle = last_output
                .is_some_and(|out| out > sent && now.saturating_duration_since(out) >= IDLE);
            if !idle {
                return None;
            }
            self.sent_at = None;
        }
        let next = self.items.pop_front()?;
        self.sent_at = Some(now);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_in_order_after_output_goes_idle() {
        let t0 = Instant::now();
        let mut q = PromptQueue::default();
        q.push("a".into());
        q.push("  ".into());
        q.push("b".into());
        assert_eq!(q.poll(t0, None).as_deref(), Some("a"));
        // 没有输出：不算结束。
        assert_eq!(q.poll(t0 + Duration::from_secs(10), None), None);
        let out = t0 + Duration::from_secs(11);
        // 有输出但未静默满 3 秒。
        assert_eq!(q.poll(out + Duration::from_secs(2), Some(out)), None);
        assert_eq!(q.poll(out + IDLE, Some(out)).as_deref(), Some("b"));
        assert_eq!(
            q.poll(out + IDLE * 10, Some(out)),
            None,
            "发出前的旧输出不算"
        );
    }

    #[test]
    fn command_end_releases_immediately() {
        let t0 = Instant::now();
        let mut q = PromptQueue::default();
        q.push("a".into());
        q.push("b".into());
        assert!(q.poll(t0, None).is_some());
        q.on_command_end();
        assert_eq!(q.poll(t0, None).as_deref(), Some("b"));
        assert!(q.in_flight());
        assert_eq!(q.pending().count(), 0);
    }
}
