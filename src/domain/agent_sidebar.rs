// @Time    : 2026/11/11
// @Author  : fzf
// @FileName: agent_sidebar.rs
// @Software: Siskin

//! Agent 侧栏的共享状态：状态枚举、条目缓存与节流常量。条目推导
//! （`derive_entry` / `format_duration` / `has_failure`）与
//! `AgentEntry` 在 `agent_entries`，按名字 re-export 到本模块，
//! 调用方路径不变。
//!
//! 只呈现已有会话的状态，不做 agent 运行时、不做并行监控后端。
//! 无标记的 shell（没装集成脚本）是合法态：没有待定命令、没有已完成
//! 命令时回退到「空闲」，不猜它在跑什么。

use std::collections::HashMap;
use std::time::{Duration, Instant};

pub(crate) use super::agent_entries::{AgentEntry, derive_entry, has_failure};

/// 侧栏刷新节流：render 每帧都到，但条目最多 250ms 重算一次，
/// 避免状态变化（每轮 PTY 输出）把帧率拖垮；开合与聚焦强制刷新。
pub(crate) const REFRESH_INTERVAL: Duration = Duration::from_millis(250);

/// Agent CLI 探测节流：遍历 `/proc` 全表比条目不便宜，压到 1s 一次；
/// 开合 / 切 tab 这类主动刷新不受它限制。
pub(crate) const AGENT_SCAN_INTERVAL: Duration = Duration::from_millis(1000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntryStatus {
    /// PTY 已请求派生，还没收到第一份输出。
    Starting,
    /// 有 `C` 没 `D`：命令正在跑。
    Running,
    /// 最近一条命令退出码为 0（缺码也算完成，只是不清楚码）。
    Succeeded,
    /// 最近一条命令退出码非 0。
    Failed,
    /// 运行中，但没有待定命令、也没有已完成命令：无标记 shell 的回退态。
    Idle,
    /// 子进程已退出。
    Exited,
    /// 会话派生失败。
    SpawnFailed,
}

/// 侧栏条目缓存：250ms 节流重算的状态。`Default` 是脏的，
/// 首帧强制算一次，否则收起时的失败红点永远是旧缓存。
#[derive(Debug)]
pub(crate) struct SidebarCache {
    pub entries: Vec<AgentEntry>,
    pub refreshed: Instant,
    pub dirty: bool,
    /// 上次 Agent CLI 探测的结果：会话 root pid → CLI 名。pid 为 key
    /// 而非会话 id，是因为会话退出后新会话拿到不同 pid，陈旧条目自然
    /// 失配；探测本身 1s 节流，不在条目同频上白扫 `/proc` 全表。
    pub agents: HashMap<i32, String>,
    pub agents_scanned: Instant,
}

impl Default for SidebarCache {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            refreshed: Instant::now(),
            dirty: true,
            agents: HashMap::new(),
            agents_scanned: Instant::now(),
        }
    }
}
