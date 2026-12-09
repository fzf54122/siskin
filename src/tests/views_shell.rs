use super::views::{click, read, redraw, window};
use gpui::{TestAppContext, px};

#[gpui::test]
fn startup_is_one_empty_session_without_dashboard_widgets(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    redraw(cx);
    assert_eq!(read(&view, cx, |app| app.sessions.len()), 1);
    for id in [
        "titlebar",
        "session-tab-0",
        "titlebar-new-session",
        "session-rail",
        "rail-row-0",
        "terminal-grid",
    ] {
        assert!(cx.debug_bounds(id).is_some(), "missing {id}");
    }
    // 旧外壳与假功能都不该再出现（原则 3）。
    for id in [
        "activity-chart",
        "cpu-card",
        "memory-card",
        "terminal-status",
        "agent-sidebar",
        "assistant-panel",
        "app-header",
        "new-siskin-agent",
        "session-navigation",
        "terminal-toolbar",
        "global-status-bar",
        "nav-settings",
    ] {
        assert!(cx.debug_bounds(id).is_none(), "unexpected {id}");
    }
}

#[gpui::test]
fn perch_snapshot_survives_navigation_until_removed(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| super::views::set_page(app, "perch"));
    redraw(cx);
    assert!(cx.debug_bounds("perch-copy").is_none());
    assert!(cx.debug_bounds("perch-command").is_none());
    click(cx, "perch-directory");
    let snapshot = read(&view, cx, |app| app.session().perch.summary()).unwrap();
    cx.simulate_keystrokes("escape");
    assert_eq!(read(&view, cx, super::views::page), "terminal");
    view.update(cx, |app, _| app.session_mut().directory = None);
    view.update(cx, |app, _| super::views::set_page(app, "perch"));
    redraw(cx);
    assert!(cx.debug_bounds("perch-copy").is_some());
    assert_eq!(
        read(&view, cx, |app| app.session().perch.summary()),
        Some(snapshot)
    );
    click(cx, "perch-directory");
    assert!(cx.debug_bounds("perch-copy").is_none());
}

#[gpui::test]
fn perch_can_be_dismissed_by_escape_or_back_button(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| super::views::set_page(app, "perch"));
    cx.simulate_keystrokes("ctrl-,");
    assert_eq!(read(&view, cx, super::views::page), "settings");

    cx.simulate_keystrokes("escape");
    assert_eq!(read(&view, cx, super::views::page), "perch");
    cx.simulate_keystrokes("escape");
    assert_eq!(read(&view, cx, super::views::page), "terminal");

    view.update(cx, |app, _| super::views::set_page(app, "perch"));
    click(cx, "perch-back");
    assert_eq!(read(&view, cx, super::views::page), "terminal");
}

#[gpui::test]
fn ctrl_shift_a_toggles_perch_drawer(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-a");
    assert_eq!(read(&view, cx, super::views::page), "perch");
    cx.simulate_keystrokes("ctrl-shift-a");
    assert_eq!(read(&view, cx, super::views::page), "terminal");
}

#[gpui::test]
fn terminal_selection_opens_perch_with_an_independent_snapshot(cx: &mut TestAppContext) {
    use super::views::wait_until;
    use crate::domain::session::SessionSpec;

    let (view, cx) = window(cx);
    redraw(cx);
    assert!(cx.debug_bounds("terminal-capture-selection").is_none());
    view.update(cx, |app, _| {
        let spec = SessionSpec::command(
            "测试选区",
            "/bin/sh".into(),
            vec!["-c".into(), "printf 'select me'; exec sleep 10".into()],
        );
        app.spawn_spec(0, &spec).expect("测试需要 PTY");
        app.session_mut().select(0, 0);
        app.session_mut().update_selection(0, 8);
    });
    wait_until(&view, cx, |app| {
        app.copy_selection_text()
            .is_some_and(|text| text.contains("select"))
    });
    let original = read(&view, cx, |app| app.copy_selection_text()).expect("需要原生选区");
    assert!(original.contains("select"));
    let active_pane = read(&view, cx, |app| app.active_pane);
    view.update(cx, |app, _| app.capture_perch_selection());
    redraw(cx);
    assert!(cx.debug_bounds("perch-selection").is_some());
    view.update(cx, |app, _| app.session_mut().clear_selection());
    assert_eq!(
        read(&view, cx, |app| app.session().perch.summary()),
        Some(format!("终端选区：{original}"))
    );
    cx.simulate_keystrokes("escape");
    assert_eq!(read(&view, cx, |app| app.active_pane), active_pane);
    assert_eq!(read(&view, cx, super::views::page), "terminal");
}

#[gpui::test]
fn scrollback_search_buttons_wrap_in_both_directions(cx: &mut TestAppContext) {
    use crate::io::history_search::HistorySpan;

    let (view, cx) = window(cx);
    view.update(cx, |app, _| app.dispatch(crate::domain::Action::OpenSearch));
    redraw(cx);
    view.update(cx, |app, _| {
        let state = app.search.as_mut().expect("已打开搜索");
        state.matches = [0, 1]
            .map(|line| HistorySpan {
                line,
                start: 0,
                end: 1,
            })
            .into();
        state.current = Some(0);
    });
    click(cx, "search-prev");
    assert_eq!(
        read(&view, cx, |app| app
            .search
            .as_ref()
            .and_then(|state| state.current)),
        Some(1)
    );
    cx.simulate_keystrokes("space");
    assert_eq!(
        read(&view, cx, |app| app
            .search
            .as_ref()
            .map(|state| state.query.clone()))
        .as_deref(),
        Some(" ")
    );
    view.update(cx, |app, _| {
        let state = app.search.as_mut().expect("已打开搜索");
        state.matches = [0, 1, 2]
            .map(|line| HistorySpan {
                line,
                start: 0,
                end: 1,
            })
            .into();
        state.current = Some(0);
    });
    let position =
        |app: &crate::app::SiskinApp| app.search.as_ref().and_then(|state| state.current);
    click(cx, "search-prev");
    assert_eq!(read(&view, cx, position), Some(2));
    cx.simulate_keystrokes("enter");
    assert_eq!(read(&view, cx, position), Some(0));
    click(cx, "search-next");
    assert_eq!(read(&view, cx, position), Some(1));
    cx.simulate_keystrokes("shift-enter");
    assert_eq!(read(&view, cx, position), Some(0));
}

#[gpui::test]
fn terminal_shell_matches_the_workspace_chrome_contract(cx: &mut TestAppContext) {
    let (_, cx) = window(cx);
    redraw(cx);
    assert_eq!(cx.debug_bounds("titlebar").unwrap().size.height, px(28.));
    assert_eq!(
        cx.debug_bounds("session-rail").unwrap().size.width,
        px(200.)
    );
    assert!(cx.debug_bounds("agent-sidebar").is_none());
}

#[gpui::test]
fn terminal_grid_follows_the_rail_width(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    // 宽窗展开 200，窄窗（≤ 1080）只在渲染时收成 28，不改偏好。
    for (width, rail_width) in [(1081., 200.), (1080., 28.)] {
        cx.simulate_resize(gpui::size(px(width), px(800.)));
        redraw(cx);
        let rail = cx.debug_bounds("session-rail").unwrap();
        let area = read(&view, cx, |app| app.pane_area);
        assert_eq!(rail.size.width, px(rail_width));
        assert_eq!(rail.bottom(), px(800.));
        assert_eq!(area.left(), rail.right());
        assert_eq!(cx.debug_bounds("terminal-grid").unwrap(), area);
    }
    assert_eq!(
        read(&view, cx, |app| app.settings.rail),
        crate::settings::RailState::Expanded
    );
}

#[gpui::test]
fn ctrl_shift_p_opens_the_command_layer(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-p");
    assert!(read(&view, cx, |app| app.palette_open()));
}

#[gpui::test]
fn ctrl_shift_o_opens_the_layer_in_session_mode(cx: &mut TestAppContext) {
    use crate::domain::surface::{LayerMode, Overlay};
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-o");
    assert!(read(&view, cx, |app| app.palette_open()));
    assert_eq!(
        read(&view, cx, |app| app.palette.as_ref().unwrap().query.clone()),
        "@"
    );
    assert_eq!(
        read(&view, cx, |app| app.surface.overlay()),
        Some(Overlay::Command(LayerMode::Sessions))
    );
}

#[gpui::test]
fn ctrl_shift_b_persists_the_rail_preference(cx: &mut TestAppContext) {
    use crate::settings::RailState;
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-b");
    assert_eq!(
        read(&view, cx, |app| app.settings.rail),
        RailState::Collapsed
    );
    cx.simulate_keystrokes("ctrl-shift-b");
    assert_eq!(
        read(&view, cx, |app| app.settings.rail),
        RailState::Expanded
    );
}

#[gpui::test]
fn ctrl_shift_e_toggles_changes_drawer(cx: &mut TestAppContext) {
    use crate::domain::surface::Drawer;
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-e");
    assert_eq!(
        read(&view, cx, |app| app.surface.drawer()),
        Some(Drawer::Changes)
    );
    cx.simulate_keystrokes("ctrl-shift-e");
    assert_eq!(read(&view, cx, |app| app.surface.drawer()), None);
}

#[gpui::test]
fn ctrl_shift_h_toggles_commands_drawer(cx: &mut TestAppContext) {
    use crate::domain::surface::Drawer;
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-h");
    assert_eq!(
        read(&view, cx, |app| app.surface.drawer()),
        Some(Drawer::Commands)
    );
    cx.simulate_keystrokes("ctrl-shift-h");
    assert_eq!(read(&view, cx, |app| app.surface.drawer()), None);
}

#[gpui::test]
fn escape_closes_layer_before_drawer_then_returns_to_terminal(cx: &mut TestAppContext) {
    use crate::domain::surface::Drawer;
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-h");
    cx.simulate_keystrokes("ctrl-k");
    assert!(read(&view, cx, |app| app.palette_open()));
    cx.simulate_keystrokes("escape");
    assert!(!read(&view, cx, |app| app.palette_open()));
    assert_eq!(
        read(&view, cx, |app| app.surface.drawer()),
        Some(Drawer::Commands)
    );
    cx.simulate_keystrokes("escape");
    assert_eq!(read(&view, cx, |app| app.surface.drawer()), None);
    assert!(read(&view, cx, |app| app.terminal_active()));
}

/// 焦点归还：每个临时层经 `Esc` 或点遮罩关闭后，Surface 回到终端，
/// 下一帧 GPUI 焦点回到视图根，之后的字符键不再被浮层吞掉。
/// 测试环境不派生 PTY，「进 PTY」以焦点与浮层状态代证。
fn assert_terminal_owns_input(
    view: &gpui::Entity<crate::app::SiskinApp>,
    cx: &mut gpui::VisualTestContext,
    what: &str,
) {
    redraw(cx);
    assert!(
        read(view, cx, |app| app.terminal_active()),
        "{what}: Surface 未回终端"
    );
    assert!(
        read(view, cx, |app| !app.palette_open()),
        "{what}: 指令层仍开着"
    );
    assert!(
        !read(view, cx, |app| app.request_focus),
        "{what}: 焦点请求未消费"
    );
    let focused = cx.update(|window, app| view.read(app).focus.is_focused(window));
    assert!(focused, "{what}: 焦点没回到视图根");
    cx.simulate_keystrokes("a");
    assert!(
        read(view, cx, |app| !app.palette_open() && app.terminal_active()),
        "{what}: 字符键被浮层吞掉"
    );
}

#[gpui::test]
fn escape_returns_focus_to_terminal_from_every_layer(cx: &mut TestAppContext) {
    use crate::domain::surface::Drawer;
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-p");
    assert!(read(&view, cx, |app| app.palette_open()));
    cx.simulate_keystrokes("escape");
    assert_terminal_owns_input(&view, cx, "指令层 Esc");
    cx.simulate_keystrokes("ctrl-,");
    assert!(read(&view, cx, |app| app.settings_open()));
    cx.simulate_keystrokes("escape");
    assert_terminal_owns_input(&view, cx, "设置 Esc");
    cx.simulate_keystrokes("ctrl-shift-e");
    assert_eq!(
        read(&view, cx, |app| app.surface.drawer()),
        Some(Drawer::Changes)
    );
    cx.simulate_keystrokes("escape");
    assert_eq!(read(&view, cx, |app| app.surface.drawer()), None);
    assert_terminal_owns_input(&view, cx, "抽屉 Esc");
}

#[gpui::test]
fn clicking_the_scrim_returns_focus_to_terminal(cx: &mut TestAppContext) {
    use gpui::{Modifiers, point};
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-p");
    redraw(cx);
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::default());
    assert_terminal_owns_input(&view, cx, "指令层点遮罩");
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    assert!(read(&view, cx, |app| app.settings_open()));
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::default());
    assert_terminal_owns_input(&view, cx, "设置点遮罩");
}
