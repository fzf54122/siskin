// @Time    : 2026/11/5 16:45
// @Author  : fzf
// @FileName: mod.rs
// @Software: Siskin

//! 应用状态。渲染在 `ui`，按键链路在 `app/keys.rs`，动作在
//! `app/actions.rs`，PTY 事件由 `app/events.rs` 消费。

mod actions;
mod agent_ops;
mod clipboard;
mod close_ops;
mod editor_ops;
pub(crate) mod events;
mod events_apply;
pub(crate) mod fuzzy;
mod ghost;
mod git_ops;
mod glass_ops;
mod keys;
mod menu_ops;
mod palette;
mod palette_entries;
pub(crate) mod pane;
mod pane_ops;
pub(crate) mod perch;
mod prefs_ops;
mod search_ops;
pub(crate) mod session;
mod sessions;
mod shell_marks;
mod state;
mod tab_ops;
mod terminal_ops;
mod theme_ops;
pub(crate) mod workspace_ops;

pub(crate) use close_ops::CloseRequest;
pub(crate) use editor_ops::FontPicker;
pub(crate) use keys::Handled;
pub(crate) use palette::{CommandPalette, PaletteItem};
pub(crate) use palette_entries::PALETTE_ENTRIES;
pub(crate) use pane::{PaneDrag, SplitDirection};
pub(crate) use search_ops::SearchState;
pub(crate) use session::Session;
pub(crate) use sessions::Sessions;

/// `mechanical` 的输入：带着窗口上下文算出来的真实值。
struct Boot {
    focus: FocusHandle,
    installed: Vec<String>,
    mono_fonts: Vec<String>,
    settings: Settings,
    sessions: Sessions,
}

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// 内嵌图片解码缓存：键为（会话 id、image_id、锚点行、锚点列、数据长度）。
pub(crate) type ImageCache = std::cell::RefCell<
    std::collections::HashMap<(u64, u32, i32, i32, usize), std::sync::Arc<gpui::RenderImage>>,
>;

use gpui::{Bounds, FocusHandle, Pixels, SharedString, WindowBackgroundAppearance};

use crate::domain::RenderMetrics;
use crate::domain::{Action, SessionSpec, ShellKind};
use crate::io::ansi::AnsiColors;
use crate::io::dbusmenu::{GlobalMenu, MenuState};
use crate::io::vt::VtEvent;
use crate::settings::{Settings, SettingsSection};
use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ColorTarget {
    Accent,
    Background,
    Foreground,
}

pub(crate) struct ColorEdit {
    pub target: ColorTarget,
    pub draft: crate::domain::text_edit::TextEdit,
    pub error: Option<String>,
    pub base: theme::CustomTheme,
}

pub(crate) struct SiskinApp {
    pub sessions: Sessions,
    /// 当前聚焦的分屏叶（会话 id）。`session()` / `session_mut()`
    /// 都指向它，键盘输入、滚动、搜索天然落在焦点 pane 上。
    pub active_pane: u64,
    /// 每个标签上次聚焦的叶，切换标签回来时恢复到它。
    pub(crate) pane_focus: std::collections::HashMap<u64, u64>,
    /// 活动标签每叶的窗口矩形。`resize_panes` 每帧按树重算，
    /// 鼠标换算与分隔线拖动都读它，不读共享的 `grid_origin`。
    pub(crate) pane_bounds: std::collections::HashMap<u64, Bounds<Pixels>>,
    /// 活动标签整块终端区的窗口矩形（tab 条下方），分屏渲染的总框。
    pub(crate) pane_area: Bounds<Pixels>,
    /// 分隔线拖动状态；与文本选区的 `drag` 是两个字段，不共用。
    pub(crate) pane_drag: Option<PaneDrag>,
    /// 滚动条 thumb 拖动状态；拖动中指针离开细条也继续处理。
    pub(crate) scrollbar_drag: Option<crate::ui::scrollbar::ScrollbarDrag>,
    pub focus: FocusHandle,
    pub mono: SharedString,
    pub ui: SharedString,
    pub mono_fonts: Vec<String>,
    pub palette: Option<CommandPalette>,
    /// 命令面板的“最近操作”：最近 5 条，最新的在前；面板打开时
    /// 空查询会把它们排在最前面。
    pub(crate) palette_recent: Vec<Action>,
    /// 终端之外的临时层：最多一个浮层加一个抽屉（见 `domain::surface`）。
    pub(crate) surface: crate::domain::surface::Surface,
    /// 变更页的 Git 状态 / diff 缓存，后台只读采集（见 `git_ops.rs`）。
    pub(crate) git_view: crate::domain::git_changes::GitView,
    pub settings_section: SettingsSection,
    pub settings: Settings,
    /// 最后一次推给平台窗口的背景外观；`None` 表示还没推过，
    /// 首帧按玻璃开关同步（`sync_glass_appearance`）。
    pub(crate) last_glass_appearance: Option<WindowBackgroundAppearance>,
    /// Updated by GPUI's desktop appearance observer.
    pub system_dark: bool,
    /// The exported global menu, when the desktop provides a registrar.
    pub menu: Option<GlobalMenu>,
    pub menu_state: MenuState,
    pub color_edit: Option<ColorEdit>,
    pub(crate) font_picker: Option<FontPicker>,
    pub(crate) close_request: Option<CloseRequest>,
    pub(crate) session_scroll: gpui::ScrollHandle,
    pub(crate) settings_scroll: gpui::ScrollHandle,
    pub(crate) request_focus: bool,
    pub(crate) directory_refreshed: Instant,
    pub(crate) edit_bounds: Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>,
    /// 最近一次配置读写失败的提示，设置页据此显示一行错误。
    pub save_error: Option<String>,
    /// 网格度量，渲染时由字体实际字形宽度推导。
    pub metrics: RenderMetrics,
    /// 已经写给窗口的标题，用于避免每帧重复设置。
    pub(crate) window_title: Option<String>,
    /// `-e <cmd>` 会话：子进程退出即关闭窗口。
    pub exit_on_child_exit: bool,
    /// 右下角的一行提示，带级别（普通提示 / 错误）。
    pub status: Option<workspace_ops::Status>,
    /// 提示到期时刻；`set_status` 设为 3 秒后，事件循环到期清除。
    pub(crate) status_until: Option<Instant>,
    /// 内嵌图片解码缓存：同一张图只解码一次；超过上限整体清空。
    pub(crate) image_cache: ImageCache,
    /// 各会话里正在跑的 Agent CLI：`(会话 id, 名称)`，来自 `/proc`。
    pub(crate) agents: Vec<(u64, String)>,
    /// 上次扫描 `/proc` 的时刻，限频 2 秒。
    pub(crate) agents_scanned: Instant,
    /// 代理会话进程树监听的 TCP 端口：会话 id → 端口，来自 `/proc/net/tcp`。
    pub(crate) agent_ports: std::collections::HashMap<u64, Vec<u16>>,
    /// Prompt Queue 输入框：目标会话 id 与草稿。`None` 表示未打开。
    pub(crate) prompt_edit: Option<(u64, crate::domain::text_edit::TextEdit)>,
    /// 代理会话目录的 diff 统计：会话 id →（文件数, +行, −行）。
    pub(crate) agent_stats: std::collections::HashMap<u64, (usize, usize, usize)>,
    pub(crate) agent_stats_pending: bool,
    pub(crate) agent_stats_at: Option<Instant>,
    /// 代理会话目录当前分支的 PR：会话 id → 摘要，来自 `gh pr view`。
    pub(crate) agent_prs: std::collections::HashMap<u64, crate::domain::pull_request::PrSummary>,
    pub(crate) agent_prs_pending: bool,
    pub(crate) agent_prs_at: Option<Instant>,
    pub window_id: u64,
    pub(crate) drag: Option<(isize, usize)>,
    /// 每个会话一条事件通道，关闭会话时按 id 移除。
    pub(crate) event_sender: Option<async_channel::Sender<(u64, VtEvent)>>,
    pub(crate) event_receiver: Option<async_channel::Receiver<(u64, VtEvent)>>,
    pub(crate) event_listening: bool,
    /// 网格左上角在窗口坐标系里的位置。由 `ui::grid` 在 prepaint 写入，
    /// 鼠标换算在事件回调里读取，两边不共享可变借用。
    pub(crate) grid_origin: Arc<std::sync::Mutex<Option<gpui::Point<Pixels>>>>,
    /// 光标矩形由 `ui::grid` 在 prepaint 写入，输入法据此定位候选框。
    pub(crate) cursor_slot: Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>,
    /// 拖选结束写入 PRIMARY 的文本。
    pub(crate) primary_queue: Vec<String>,
    /// OSC 52 与会话复制写入的剪贴板内容，由 UI 线程落到系统剪贴板。
    pub(crate) clipboard_queue: Vec<String>,
    /// 子进程退出后请求关闭窗口（`-e` 场景）。
    pub(crate) request_quit: bool,
    /// `-e` 启动时待派生的命令会话。
    pub(crate) pending_spec: Option<SessionSpec>,
    /// 配置已改动但还没落盘的时间点，用于 500ms 防抖。
    pub(crate) dirty_since: Option<Instant>,
    /// 上次退出时保存的会话快照，启动时可据此恢复 cwd。
    pub(crate) restored: Vec<crate::io::preferences::SessionSnapshot>,
    /// `Ctrl+Shift+F` 打开的搜索条。`None` 表示未打开。
    pub(crate) search: Option<SearchState>,
    /// 标签拖拽状态（手动鼠标方案，见 `tab_ops.rs`）。
    pub(crate) tab_drag: Option<tab_ops::TabDrag>,
    /// 拖拽换过位后，松开那下合成的 click 要吞掉，不选标签。
    pub(crate) tab_click_suppressed: bool,
    /// 正在内联重命名的标签。`None` 表示没有在改名。
    pub(crate) tab_rename: Option<tab_ops::TabRename>,
    preferences_path: Option<PathBuf>,
    preferences_loaded: bool,
}

impl SiskinApp {
    /// 启动时的已装字体、等宽字体候选、设置与首个会话；
    /// `new` 本身有 60 行上限，前置准备抽到这里。
    fn starting_state(
        cx: &mut gpui::Context<Self>,
    ) -> (Vec<String>, Vec<String>, Settings, Sessions) {
        let installed = cx.text_system().all_font_names();
        let mono_fonts = theme::mono_fonts(&installed);
        let mut settings = Settings::default();
        settings.resolve_theme(false);
        let sessions = Sessions::new(Session::starting(0, "终端", settings.shell));
        (installed, mono_fonts, settings, sessions)
    }

    pub fn new(cx: &mut gpui::Context<Self>) -> Self {
        let (installed, mono_fonts, settings, sessions) = Self::starting_state(cx);
        Self::mechanical(Boot {
            focus: cx.focus_handle(),
            installed,
            mono_fonts,
            settings,
            sessions,
        })
    }

    pub(crate) fn theme(&self) -> theme::Palette {
        self.settings
            .palette_for(self.settings.mode, self.system_dark)
    }

    pub(crate) fn ansi(&self) -> AnsiColors {
        AnsiColors::from_palette(&self.theme())
    }

    pub(crate) fn dispatch(&mut self, action: Action) -> crate::domain::ActionEffect {
        action.run(self)
    }

    // ---- 页面与会话 ----

    /// 焦点 pane 的会话；`active_pane` 失效时退回活动标签，
    /// 这样旧的调用点在分屏数据还没建好时也不会取到空引用。
    pub(crate) fn session(&self) -> &Session {
        match self.session_by_id(self.active_pane) {
            Some(session) => session,
            None => self.sessions.active(),
        }
    }

    pub(crate) fn session_mut(&mut self) -> &mut Session {
        // 下标在 `Sessions::focused_mut` 里按 id 校验、取不到退回活动标签，
        // 这样旧的调用点在分屏数据还没建好时也不会取空引用。
        self.sessions.focused_mut(self.active_pane)
    }

    pub(crate) fn active_index(&self) -> usize {
        self.sessions.active_index()
    }

    /// Shell 预设改动只影响新会话；正在运行的会话已经有自己的进程。
    pub(crate) fn set_shell(&mut self, kind: ShellKind) {
        self.settings.shell = kind;
        self.commit_settings();
    }

    /// P0 性能采样开/关。只翻共享采样器的开关，不写终端内容、
    /// 不改会话状态；关闭时清空已采样本，避免旧数据混进新基线。
    pub(crate) fn toggle_perf(&mut self) {
        let enabled = !crate::domain::perf::is_enabled();
        crate::domain::perf::set_enabled(enabled);
    }

    // ---- 查询 ----
}

/// `SessionSpec` 只在 `-e` 启动时由 `main` 构造，这里留一个构造入口，
/// 避免把命令行参数解析塞进应用状态。
impl SiskinApp {
    pub(crate) fn with_command(mut self, spec: SessionSpec) -> Self {
        self.sessions.active_mut().title = spec.title.clone().into();
        self.pending_spec = Some(spec);
        self.exit_on_child_exit = true;
        self
    }
}
