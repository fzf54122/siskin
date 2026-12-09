// @Time    : 2026/11/4 20:18
// @Author  : fzf
// @FileName: views.rs
// @Software: Siskin

use crate::{
    app::SiskinApp, domain::Action, io::dbusmenu::MenuEvent, settings::ShellKind, theme::ThemeId,
};
use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext, px, size};

/// 旧 `Page` 的测试视角：设置浮层 > 栖木抽屉 > 终端。
pub(super) fn page(app: &SiskinApp) -> &'static str {
    if app.settings_open() {
        "settings"
    } else if app.surface.drawer() == Some(crate::domain::surface::Drawer::Perch) {
        "perch"
    } else {
        "terminal"
    }
}

pub(super) fn set_page(app: &mut SiskinApp, page: &str) {
    match page {
        "settings" => app.open_settings(),
        "perch" => app.open_drawer(crate::domain::surface::Drawer::Perch),
        _ => app.show_terminal(),
    }
}

pub(super) fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, app| window.draw(app).clear(app));
}

pub(super) fn click(cx: &mut VisualTestContext, id: &'static str) {
    redraw(cx);
    let bounds = cx
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("missing element {id}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    redraw(cx);
}

pub(super) fn window(cx: &mut TestAppContext) -> (Entity<SiskinApp>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let app = SiskinApp::new(cx);
        app.focus.focus(window, cx);
        app
    });
    cx.simulate_resize(size(px(1240.), px(800.)));
    (view, cx)
}

pub(super) fn read<T>(
    view: &Entity<SiskinApp>,
    cx: &mut VisualTestContext,
    f: impl FnOnce(&SiskinApp) -> T,
) -> T {
    cx.update(|_, app| f(view.read(app)))
}

/// 轮询到条件成立或超时。真实 PTY 异步派生并上报事件，后台循环与断言
/// 在赛跑，固定 sleep 既慢又仍会偶发失败，所以用轮询等稳态。
pub(super) fn wait_until(
    view: &Entity<SiskinApp>,
    cx: &mut VisualTestContext,
    predicate: impl Fn(&SiskinApp) -> bool,
) {
    // 不用 `read`：它收 `FnOnce`，轮询需要反复调用同一个闭包。
    for _ in 0..200 {
        let satisfied = cx.update(|_, app| predicate(view.read(app)));
        if satisfied {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// 没有真实 PTY 时（测试环境不派生进程），终端卡片仍然要渲染网格区域，
/// 只是不消费字符输入。
#[gpui::test]
fn terminal_grid_renders_without_a_pty(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    redraw(cx);
    assert!(cx.debug_bounds("terminal-grid").is_some());
    cx.simulate_keystrokes("enter");
    assert!(read(&view, cx, |app| !app.session().frame.rows.is_empty()));
}

#[gpui::test]
fn sessions_add_and_switch_tabs(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    click(cx, "titlebar-new-session");
    wait_until(&view, cx, |app| app.sessions.len() == 2);
    assert_eq!(read(&view, cx, |app| app.sessions.len()), 2);
    // 等真实 PTY 的首屏事件回流后再操作，避免与事件循环抢状态。
    wait_until(&view, cx, |app| app.active_index() == 1);
    // 点第 0 个 tab 应当切回它。确认框的分支由仓储层测试覆盖，
    // 这里只验证 tab 的点击链路与 id 稳定。
    click(cx, "session-tab-0");
    assert_eq!(read(&view, cx, |app| app.active_index()), 0);
    assert_eq!(
        read(&view, cx, |app| app.sessions.len()),
        2,
        "切会话不该增减会话数"
    );
}

#[gpui::test]
fn theme_modes_fonts_and_shell_options_update_immediately(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    click(cx, "theme-mode-2");
    assert_eq!(read(&view, cx, |app| app.theme().id), ThemeId::Graphite);
    click(cx, "settings-section-2");
    click(cx, "shell-1");
    assert_eq!(read(&view, cx, |app| app.settings.shell), ShellKind::Bash);
    click(cx, "settings-section-2");
    let initial = read(&view, cx, |app| app.settings.font_index);
    click(cx, "font-up");
    assert_eq!(read(&view, cx, |app| app.settings.font_index), initial + 1);
    click(cx, "font-down");
    assert_eq!(read(&view, cx, |app| app.settings.font_index), initial);
    click(cx, "toggle-font-picker");
    click(cx, "font-0");
    assert_eq!(read(&view, cx, |app| app.settings.font_family), 0);
}

#[gpui::test]
fn minimum_window_keeps_tabs_and_workspace_visible(cx: &mut TestAppContext) {
    let (_, cx) = window(cx);
    cx.simulate_resize(size(px(960.), px(640.)));
    redraw(cx);
    for id in [
        "session-tab-0",
        "titlebar-new-session",
        "session-rail",
        "terminal-grid",
    ] {
        let bounds = cx.debug_bounds(id).unwrap();
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(1200.),
            "{id}: {bounds:?}"
        );
        assert!(
            bounds.top() >= px(0.) && bounds.bottom() <= px(640.),
            "{id}: {bounds:?}"
        );
    }
    // 窄窗口隐藏右侧工作台，让终端区收回完整宽度。
    let terminal_column = cx.debug_bounds("terminal-column").unwrap();
    assert!(terminal_column.left() >= px(0.));
    assert!(terminal_column.size.width <= px(960.));
    assert!(terminal_column.size.height > px(500.));
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    click(cx, "settings-section-1");
    for id in [
        "settings-section-0",
        "settings-section-4",
        "theme-mode-0",
        "theme-mode-3",
    ] {
        let bounds = cx.debug_bounds(id).unwrap();
        assert!(bounds.right() <= px(960.), "{id}: {bounds:?}");
    }
}

#[gpui::test]
fn terminal_and_settings_typography_follow_the_selected_palette(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    click(cx, "theme-mode-2");
    assert!(read(&view, cx, |app| app.theme().dark));
    assert_eq!(read(&view, cx, |app| app.theme().ink), 0xedf3ff);
    click(cx, "settings-done");
    assert!(read(&view, cx, |app| app.theme().dark));
    assert!(cx.debug_bounds("terminal-grid").is_some());
}

#[gpui::test]
fn custom_rgb_edits_validate_and_apply_to_terminal(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    click(cx, "theme-mode-3");
    click(cx, "color-background");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("101827");
    cx.simulate_keystrokes("enter");
    assert_eq!(read(&view, cx, |app| app.theme().terminal), 0x101827);
    click(cx, "color-accent");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("abc");
    cx.simulate_keystrokes("enter");
    assert!(read(&view, cx, |app| app
        .color_edit
        .as_ref()
        .unwrap()
        .error
        .is_some()));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("61aaff");
    cx.simulate_keystrokes("enter");
    assert_eq!(read(&view, cx, |app| app.theme().accent), 0x61aaff);
}

#[gpui::test]
fn command_palette_and_navigation_shortcuts_work(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    redraw(cx);
    cx.simulate_keystrokes("ctrl-k");
    assert!(read(&view, cx, |app| app.palette_open()));
    cx.simulate_input("clear");
    cx.simulate_keystrokes("enter");
    assert!(!read(&view, cx, |app| app.palette_open()));
    cx.simulate_keystrokes("ctrl-,");
    assert_eq!(read(&view, cx, super::views::page), "settings");
    cx.simulate_keystrokes("ctrl-1");
    assert_eq!(read(&view, cx, super::views::page), "terminal");
}

#[gpui::test]
fn idle_menu_events_wake_the_view_without_input(cx: &mut TestAppContext) {
    let (sender, events) = async_channel::bounded(8);
    let view = cx.new(|cx| {
        let mut app = SiskinApp::new(cx);
        app.attach_menu_events(events, cx);
        app
    });
    sender
        .try_send(MenuEvent::Action(Action::OpenSettings))
        .unwrap();
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |app, _| super::views::page(app)),
        "settings"
    );
    drop(sender);
    cx.run_until_parked();
}

#[gpui::test]
fn desktop_window_controls_are_not_duplicated_inside_the_app(cx: &mut TestAppContext) {
    let (_, cx) = window(cx);
    redraw(cx);
    for id in [
        "win-min",
        "win-max",
        "win-close",
        "win-fullscreen",
        "toggle-rail",
    ] {
        assert!(cx.debug_bounds(id).is_none());
    }
    assert!(cx.debug_bounds("settings-section-0").is_none());
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    click(cx, "settings-section-0");
    assert!(cx.debug_bounds("settings-dbus-refresh").is_some());
    assert!(cx.debug_bounds("terminal-status").is_none());
}
