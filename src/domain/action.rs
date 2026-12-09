// @Time    : 2026/11/5 16:32
// @Author  : fzf
// @FileName: action.rs
// @Software: Siskin

//! 用户动作。菜单、命令面板、快捷键三处入口都产出这个枚举，执行在
//! `app/actions.rs`。放在 domain 是为了让 `io::dbusmenu` 能直接产出动作，
//! 而不必反向依赖应用层。

use crate::domain::shell_spec::ShellKind;
use crate::theme::ThemeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    NewSession,
    CloseSession,
    Clear,
    Quit,
    OpenPalette,
    /// 指令层直接进 `@` 会话模式（Ctrl+Shift+O）。
    OpenSessionLayer,
    OpenSettings,
    OpenTerminal,
    CycleThemeMode,
    /// 从命令面板点选一套i置主题；见 `Settings::set_theme`。
    SetTheme(ThemeId),
    FontLarger,
    FontSmaller,
    NextSession,
    PreviousSession,
    /// 上下分屏：横向分隔线，新 pane 在下方。
    SplitHorizontal,
    /// 左右分屏：纵向分隔线，新 pane 在右方。
    SplitVertical,
    FocusNextPane,
    FocusPrevPane,
    ClosePane,
    SetShell(ShellKind),
    ScrollPageUp,
    ScrollPageDown,
    ScrollToTop,
    ScrollToBottom,
    NextCommand,
    PreviousCommand,
    OpenSearch,
    TogglePerf,
    /// 玻璃效果开/关（Ctrl+Shift+G）：浮层回到实色或恢复半透明磨砂。
    ToggleGlass,
    /// 玻璃透度三档循环：0.85 → 0.90 → 0.95。
    CycleGlassOpacity,
    /// 重命名当前（活动）标签：双击标签是同一入口。
    RenameSession,
    /// 会话栏展开 / 收起（Ctrl+Shift+B）。
    ToggleRail,
    /// 把终端选区收进栖木（Ctrl+Shift+S）。
    CapturePerchSelection,
    /// 命令抽屉开/关（Ctrl+Shift+H）。
    /// 变更抽屉开/关（Ctrl+Shift+E）。
    ToggleChangesDrawer,
    ToggleCommandsDrawer,
    /// 栖木抽屉开/关（Ctrl+Shift+A）。
    TogglePerchDrawer,
    ToggleAgentsDrawer,
}

/// 动作的副作用范围。图形层据此决定刷新窗口还是退出。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActionEffect {
    Redraw,
    Quit,
}
