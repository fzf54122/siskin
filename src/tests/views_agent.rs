use super::views::{click, read, redraw, window};
use gpui::TestAppContext;

#[gpui::test]
fn background_output_marks_unread_until_selected(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| app.new_session());
    let (first, active) = read(&view, cx, |app| {
        (app.sessions.get(0).unwrap().id, app.active_index())
    });
    assert_eq!(active, 1);
    view.update(cx, |app, _| app.mark_session_output(first));
    assert!(read(&view, cx, |app| app
        .sessions
        .get(0)
        .unwrap()
        .attention
        .unread()));
    let second = read(&view, cx, |app| app.sessions.get(1).unwrap().id);
    view.update(cx, |app, _| app.mark_session_output(second));
    assert!(!read(&view, cx, |app| app
        .sessions
        .get(1)
        .unwrap()
        .attention
        .unread()));
    view.update(cx, |app, _| app.select_session(0));
    assert!(!read(&view, cx, |app| app
        .sessions
        .get(0)
        .unwrap()
        .attention
        .unread()));
}

#[gpui::test]
fn nonzero_exit_is_red_and_beats_unread(cx: &mut TestAppContext) {
    use crate::domain::{ExitInfo, SessionState};
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        let p = app.theme();
        let s = app.session_mut();
        s.state = SessionState::Exited(ExitInfo::from_status(Some(0)));
        assert_eq!(
            crate::app::SiskinApp::status_color(app.session(), &p),
            p.faint
        );
        let s = app.session_mut();
        s.state = SessionState::Exited(ExitInfo::from_status(Some(2)));
        s.attention.on_output(false);
        assert_eq!(
            crate::app::SiskinApp::status_color(app.session(), &p),
            p.error
        );
    });
}

#[gpui::test]
fn titlebar_tab_dot_shows_for_unread_and_failed_only(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| app.new_session());
    redraw(cx);
    assert!(cx.debug_bounds("tab-dot-0").is_none(), "普通标签不画点");
    let first = read(&view, cx, |app| app.sessions.get(0).unwrap().id);
    view.update(cx, |app, _| app.mark_session_output(first));
    redraw(cx);
    assert!(cx.debug_bounds("tab-dot-0").is_some(), "后台未读要亮点");
    view.update(cx, |app, _| app.select_session(0));
    redraw(cx);
    assert!(cx.debug_bounds("tab-dot-0").is_none(), "切过去后清除");
    view.update(cx, |app, _| {
        app.sessions
            .get_mut(0)
            .unwrap()
            .attention
            .on_command_end(false, Some(1))
    });
    redraw(cx);
    assert!(cx.debug_bounds("tab-dot-0").is_some(), "后台命令失败要亮点");
}

#[gpui::test]
fn grid_images_maps_cells_and_reuses_decoded_texture(cx: &mut TestAppContext) {
    use crate::domain::images::{CellRect, PixelFormat, PlacedImage};
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        app.session_mut().images.insert(PlacedImage {
            image_id: 7,
            line: 0,
            column: 2,
            columns: 2,
            rows: 1,
            width: Some(1),
            height: Some(1),
            format: PixelFormat::Rgba,
            data: vec![1, 2, 3, 4],
        });
        let first = app.grid_images(app.session());
        let second = app.grid_images(app.session());
        assert_eq!(first.len(), 1);
        assert_eq!(
            first[0].0,
            CellRect {
                row: 0,
                column: 2,
                columns: 2,
                rows: 1
            }
        );
        assert!(std::sync::Arc::ptr_eq(&first[0].1, &second[0].1));
        assert_eq!(app.image_cache.borrow().len(), 1);
    });
}

#[gpui::test]
fn ctrl_shift_i_needs_a_detected_agent(cx: &mut TestAppContext) {
    use crate::domain::surface::Drawer;
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-shift-i");
    assert_eq!(read(&view, cx, |app| app.surface.drawer()), None);
    view.update(cx, |app, _| {
        let id = app.sessions.active().id;
        app.agents = vec![(id, "claude".to_string())];
        app.agents_scanned = std::time::Instant::now();
    });
    cx.simulate_keystrokes("ctrl-shift-i");
    assert_eq!(
        read(&view, cx, |app| app.surface.drawer()),
        Some(Drawer::Agents)
    );
    cx.update(|window, app| window.draw(app).clear(app));
    assert!(
        cx.debug_bounds("agents-drawer").is_some(),
        "代理卡片区应渲染"
    );
    cx.simulate_keystrokes("ctrl-shift-i");
    assert_eq!(read(&view, cx, |app| app.surface.drawer()), None);
}

#[gpui::test]
fn agent_prompt_input_queues_a_prompt(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        let id = app.sessions.active().id;
        app.agents = vec![(id, "claude".to_string())];
        app.agents_scanned = std::time::Instant::now();
    });
    cx.simulate_keystrokes("ctrl-shift-i");
    click(cx, "agent-queue-add");
    assert!(read(&view, cx, |app| app.prompt_edit.is_some()));
    cx.simulate_keystrokes("h i enter");
    let queued = read(&view, cx, |app| {
        let queue = &app.sessions.active().prompt_queue;
        queue.pending().count() + usize::from(queue.in_flight())
    });
    assert_eq!(queued, 1, "回车后提示应进队列（或已发出）");
    assert!(read(&view, cx, |app| app.prompt_edit.is_none()));
}

#[gpui::test]
fn preview_button_needs_a_listening_port(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        let id = app.sessions.active().id;
        app.agents = vec![(id, "claude".to_string())];
        app.agents_scanned = std::time::Instant::now();
    });
    cx.simulate_keystrokes("ctrl-shift-i");
    redraw(cx);
    assert!(
        cx.debug_bounds("agent-preview-open").is_none(),
        "无端口时不显示"
    );
    view.update(cx, |app, _| {
        let id = app.sessions.active().id;
        app.agent_ports.insert(id, vec![5173]);
    });
    redraw(cx);
    assert!(
        cx.debug_bounds("agent-preview-open").is_some(),
        "有端口时显示"
    );
    assert_eq!(read(&view, cx, |app| app.preview_port()), Some(5173));
}
