// @Time    : 2026/12/9 12:10
// @Author  : fzf
// @FileName: events_apply.rs
// @Software: Siskin

//! VT 事件落到会话状态的具体动作：标题、剪贴板队列、退出、图片、性能样本。
//! 从 `events.rs` 按行搬出，逻辑未改；事件分发与轮询留在 `events.rs`。

use super::SiskinApp;
use super::events::MAX_CLIPBOARD_WRITES;

impl SiskinApp {
    /// OSC 终端标题复位：清掉会话的窗口标题。
    pub(super) fn reset_title(&mut self, id: u64) {
        if let Some(index) = self.sessions.position(id)
            && let Some(session) = self.sessions.get_mut(index)
        {
            session.window_title = None;
        }
    }

    /// OSC 133 标记不可合并、不可乱序：按通道顺序进命令记录。
    /// 同段输出的 Wakeup 随后就到，脏标记由它负责，这里不重复标。
    pub(super) fn apply_shell_mark_event(
        &mut self,
        id: u64,
        mark: crate::domain::shell_marks::ShellMark,
    ) {
        let active = self.sessions.active_index();
        if let Some(index) = self.sessions.position(id)
            && let Some(session) = self.sessions.get_mut(index)
        {
            // 后台会话命令非 0 退出：标记失败，切过去时清除。
            if let crate::domain::shell_marks::Osc133Mark::CommandEnd { exit_code } = &mark.mark {
                session
                    .attention
                    .on_command_end(index == active, *exit_code);
            }
            session.apply_shell_mark(mark);
        }
    }

    /// 程序要求终端回话：直接写回同一个 PTY。
    pub(super) fn apply_pty_write(&mut self, id: u64, text: &str) {
        if let Some(index) = self.sessions.position(id)
            && let Some(session) = self.sessions.get_mut(index)
        {
            session.write(text.as_bytes());
        }
    }

    /// 剪贴板写请求进队，超上限时丢最老的一条。同步时按序写进系统
    /// 剪贴板，只有最后一条真正生效，丢旧的不影响最终内容。
    pub(super) fn push_clipboard_write(&mut self, text: String) {
        if self.clipboard_queue.len() >= MAX_CLIPBOARD_WRITES {
            self.clipboard_queue.remove(0);
        }
        self.clipboard_queue.push(text);
    }

    /// 只刷新这一轮真有输出的会话。空闲会话的 Frame 是准确的，
    /// 重新构一次纯属白锁 PTY、白拷贝一帧网格。
    pub(super) fn refresh_dirty_sessions(
        &mut self,
        colors: &crate::io::ansi::AnsiColors,
    ) -> (u32, std::time::Duration) {
        let mut refreshed: u32 = 0;
        let mut build = std::time::Duration::ZERO;
        for index in 0..self.sessions.len() {
            if let Some(session) = self.sessions.get_mut(index)
                && session.frame_dirty()
            {
                build += session.refresh(colors);
                refreshed = refreshed.saturating_add(1);
            }
        }
        (refreshed, build)
    }

    pub(super) fn apply_exits(&mut self, exited: Vec<(u64, Option<i32>)>) -> bool {
        let mut changed = false;
        for (id, code) in exited {
            let Some(index) = self.sessions.position(id) else {
                continue;
            };
            if let Some(session) = self.sessions.get_mut(index) {
                session.mark_exited(code);
                session.mark_output();
            }
            changed = true;
            if self.exit_on_child_exit && index == self.active_index() {
                self.request_quit = true;
                continue;
            }
            // 子进程已退出：会话不再运行，`needs_close_confirmation`
            // 要求 is_running，已退出会话不会弹确认——按 Ghostty 的
            // 行为直接关掉该标签/窗格，不留死格等人按 Enter。
            // 最后标签走 `finish_close`，照样是请求退出窗口。
            if let Some(index) = self.sessions.position(id) {
                self.close_session(index);
            }
        }
        changed
    }

    pub(super) fn record_perf(
        &self,
        started: std::time::Instant,
        frame_build: std::time::Duration,
        pty_events: u32,
        sessions_refreshed: u32,
    ) {
        if !crate::domain::perf::is_enabled() {
            return;
        }
        // 缓存命中数由 prepaint 补进同一条样本：app 层不反向依赖 ui。
        crate::domain::perf::record(crate::domain::perf::PerfSample {
            frame_time: started.elapsed(),
            shape_time: std::time::Duration::ZERO,
            frame_build_time: frame_build,
            pty_events,
            sessions_refreshed,
            draw_tasks: 0,
            shape_hits: 0,
            shape_misses: 0,
        });
    }

    /// 标记某个会话有新输出。会话已关闭时静默忽略：关闭与事件可能并发。
    pub(crate) fn mark_session_output(&mut self, id: u64) {
        let active = self.active_index();
        if let Some(index) = self.sessions.position(id)
            && let Some(session) = self.sessions.get_mut(index)
        {
            session.mark_output();
            session.attention.on_output(index == active);
        }
    }

    /// OSC 0/2 标题。只影响窗口标题与标题栏副标题，不改会话名：
    /// 否则 `vim` 打开文件、`ssh` 登录都会把标签改名，用户找不到会话。
    pub(super) fn apply_title(&mut self, id: u64, title: &str) {
        if self.sessions.position(id).is_none() {
            return;
        }
        if let Some(index) = self.sessions.position(id)
            && let Some(session) = self.sessions.get_mut(index)
        {
            session.window_title = Some(title.to_string()).filter(|title| !title.is_empty());
        }
    }

    /// 读线程传来的图片落进会话存储；绘制层按锚点读取。
    pub(super) fn store_image(
        &mut self,
        id: u64,
        line: i32,
        column: i32,
        image: crate::io::kitty_graphics::KittyImage,
    ) {
        use crate::domain::images::{PixelFormat, PlacedImage};
        use crate::io::kitty_graphics::KittyFormat;
        let Some(index) = self.sessions.position(id) else {
            return;
        };
        let Some(session) = self.sessions.get_mut(index) else {
            return;
        };
        session.images.insert(PlacedImage {
            image_id: image.image_id,
            line,
            column,
            columns: image.columns,
            rows: image.rows,
            width: image.width,
            height: image.height,
            format: match image.format {
                KittyFormat::Rgb => PixelFormat::Rgb,
                KittyFormat::Rgba => PixelFormat::Rgba,
                KittyFormat::Png => PixelFormat::Png,
            },
            data: image.data,
        });
        // 锚点比当前行高出「回滚上限 + 屏幕行数」的图已滚出回滚区。
        let horizon = (crate::app::session::SCROLLBACK_LINES + session.rows) as i32;
        session.images.prune_above(line - horizon);
        session.mark_output();
    }
}
