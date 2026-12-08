use super::views::{click, read, redraw, window};
use gpui::{TestAppContext, px};

#[gpui::test]
fn startup_is_one_empty_session_without_dashboard_widgets(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    redraw(cx);
    assert_eq!(read(&view, cx, |app| app.sessions.len()), 1);
    for id in ["terminal-card", "session-0", "new-session", "nav-settings"] {
        assert!(cx.debug_bounds(id).is_some(), "missing {id}");
    }
    for id in [
        "activity-chart",
        "cpu-card",
        "memory-card",
        "terminal-status",
    ] {
        assert!(
            cx.debug_bounds(id).is_none(),
            "unexpected dashboard item {id}"
        );
    }
    assert!(cx.debug_bounds("agent-sidebar").is_none());
    assert!(cx.debug_bounds("assistant-panel").is_none());
    assert!(cx.debug_bounds("brand-mark").is_some());
    assert!(cx.debug_bounds("header-terminal").is_some());
    assert!(cx.debug_bounds("new-siskin-agent").is_some());
    assert!(cx.debug_bounds("session-navigation").is_some());
    assert!(cx.debug_bounds("session-rail-0").is_some());
    assert!(cx.debug_bounds("terminal-toolbar").is_some());
    assert!(cx.debug_bounds("global-status-bar").is_some());
}

#[gpui::test]
fn perch_opens_without_starting_external_provider(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    click(cx, "new-siskin-agent");
    assert!(cx.debug_bounds("perch-page").is_some());
    assert!(cx.debug_bounds("terminal-grid").is_none());
    click(cx, "perch-settings");

    assert_eq!(
        read(&view, cx, |app| app.page),
        crate::settings::Page::Settings
    );
    assert_eq!(
        read(&view, cx, |app| app.settings_section),
        crate::settings::SettingsSection::SiskinAgent
    );
    assert_eq!(read(&view, cx, |app| app.sessions.len()), 1);
}

#[gpui::test]
fn session_rail_has_a_siskin_agent_entry(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    redraw(cx);
    assert!(cx.debug_bounds("session-rail-siskin-agent").is_some());

    click(cx, "session-rail-siskin-agent");
    assert_eq!(
        read(&view, cx, |app| app.page),
        crate::settings::Page::Perch
    );
}

#[gpui::test]
fn perch_snapshot_survives_navigation_until_removed(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-a");
    redraw(cx);
    assert!(cx.debug_bounds("perch-copy").is_none());
    assert!(cx.debug_bounds("perch-command").is_none());
    click(cx, "perch-directory");
    let snapshot = read(&view, cx, |app| app.session().perch.summary()).unwrap();
    cx.simulate_keystrokes("escape");
    assert_eq!(
        read(&view, cx, |app| app.page),
        crate::settings::Page::Terminal
    );
    view.update(cx, |app, _| app.session_mut().directory = None);
    click(cx, "new-siskin-agent");
    assert!(cx.debug_bounds("perch-copy").is_some());
    assert_eq!(
        read(&view, cx, |app| app.session().perch.summary()),
        Some(snapshot)
    );
    click(cx, "perch-directory");
    assert!(cx.debug_bounds("perch-copy").is_none());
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
    click(cx, "terminal-capture-selection");
    assert!(cx.debug_bounds("perch-selection").is_some());
    view.update(cx, |app, _| app.session_mut().clear_selection());
    assert_eq!(
        read(&view, cx, |app| app.session().perch.summary()),
        Some(format!("终端选区：{original}"))
    );
    cx.simulate_keystrokes("escape");
    assert_eq!(read(&view, cx, |app| app.active_pane), active_pane);
    assert_eq!(
        read(&view, cx, |app| app.page),
        crate::settings::Page::Terminal
    );
}

#[gpui::test]
fn scrollback_search_buttons_wrap_in_both_directions(cx: &mut TestAppContext) {
    use crate::io::history_search::HistorySpan;

    let (view, cx) = window(cx);
    click(cx, "workspace-search");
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

    assert_eq!(cx.debug_bounds("app-header").unwrap().size.height, px(62.));
    assert_eq!(
        cx.debug_bounds("session-navigation").unwrap().size.width,
        px(236.)
    );
    assert_eq!(
        cx.debug_bounds("session-tabs").unwrap().size.height,
        px(43.)
    );
    assert_eq!(
        cx.debug_bounds("terminal-toolbar").unwrap().size.height,
        px(42.)
    );
    assert!(cx.debug_bounds("agent-sidebar").is_none());
}

#[gpui::test]
fn terminal_grid_and_canvas_footer_follow_the_rail_and_inspector(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    click(cx, "toggle-agent-sidebar");
    for (width, rail_width, inspector_width) in [(1081., 236., 315.), (1080., 58., 0.)] {
        cx.simulate_resize(gpui::size(px(width), px(800.)));
        redraw(cx);
        let rail = cx.debug_bounds("session-navigation").unwrap();
        let toolbar = cx.debug_bounds("terminal-toolbar").unwrap();
        let footer = cx.debug_bounds("global-status-bar").unwrap();
        let area = read(&view, cx, |app| app.pane_area);
        let grid = cx.debug_bounds("terminal-grid").unwrap();
        assert_eq!(grid, area);
        assert_eq!(rail.size.width, px(rail_width));
        assert_eq!(rail.bottom(), px(800.));
        assert_eq!(footer.left(), rail.right());
        assert_eq!(footer.right(), px(width - inspector_width));
        assert_eq!(footer.bottom(), px(800.));
        assert_eq!(area.left(), rail.right());
        assert_eq!(area.right(), footer.right());
        assert_eq!(area.top(), toolbar.bottom());
        assert_eq!(area.bottom(), footer.top());
        if inspector_width > 0. {
            let inspector = cx.debug_bounds("agent-sidebar").unwrap();
            assert_eq!(inspector.left(), area.right());
            assert_eq!(inspector.right(), px(width));
            assert_eq!(inspector.bottom(), px(800.));
            assert_eq!(
                cx.debug_bounds("agent-panel-tabs").unwrap().size.height,
                px(43.)
            );
        } else {
            assert!(cx.debug_bounds("agent-sidebar").is_none());
        }
    }
    cx.simulate_resize(gpui::size(px(1240.), px(800.)));
    redraw(cx);
    assert!(cx.debug_bounds("assistant-panel").is_some());
}

#[gpui::test]
fn inspector_toggle_closes_changes_and_reopens_assistant(cx: &mut TestAppContext) {
    let (_, cx) = window(cx);
    click(cx, "toggle-agent-sidebar");
    click(cx, "agent-tab-changes");
    assert!(cx.debug_bounds("changes-panel").is_some());
    click(cx, "toggle-agent-sidebar");
    assert!(cx.debug_bounds("agent-sidebar").is_none());
    click(cx, "toggle-agent-sidebar");
    assert!(cx.debug_bounds("assistant-panel").is_some());
    assert!(cx.debug_bounds("changes-panel").is_none());
}

#[gpui::test]
fn ai_workspace_tabs_show_real_state_and_honest_placeholders(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    redraw(cx);
    click(cx, "toggle-agent-sidebar");
    assert!(cx.debug_bounds("assistant-panel").is_some());
    assert!(cx.debug_bounds("assistant-perch").is_some());

    click(cx, "agent-tab-tasks");
    assert!(cx.debug_bounds("agent-task-list").is_some());
    assert_eq!(
        read(&view, cx, |app| app.agent_panel_tab()),
        crate::app::AgentPanelTab::Tasks
    );

    click(cx, "agent-tab-changes");
    assert!(cx.debug_bounds("changes-panel").is_some());
    click(cx, "agent-tab-assistant");
    assert!(cx.debug_bounds("assistant-panel").is_some());
}
