use super::views::{click, read, redraw, window};
use gpui::TestAppContext;

#[gpui::test]
fn status_toast_expires_after_three_seconds(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| app.set_status("保存失败".into()));
    let now = std::time::Instant::now();
    assert!(!view.update(cx, |app, _| app.expire_status(now)));
    assert!(read(&view, cx, |app| app.status.is_some()));
    assert!(view.update(cx, |app, _| {
        app.expire_status(now + std::time::Duration::from_secs(3))
    }));
    assert!(read(&view, cx, |app| app.status.is_none()));
}

#[gpui::test]
fn newer_status_restarts_the_timer(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| app.set_status("旧".into()));
    let first = read(&view, cx, |app| app.status_until.unwrap());
    std::thread::sleep(std::time::Duration::from_millis(5));
    view.update(cx, |app, _| app.set_status("新".into()));
    assert!(!view.update(cx, |app, _| app.expire_status(first)));
    assert_eq!(
        read(&view, cx, |app| app
            .status
            .as_ref()
            .map(|s| s.message.clone()))
        .as_deref(),
        Some("新")
    );
}

#[gpui::test]
fn tab_position_rail_only_hides_titlebar_tabs(cx: &mut TestAppContext) {
    use crate::settings::TabPosition;
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    click(cx, "settings-section-0");
    click(cx, "tab-position-rail");
    assert_eq!(
        read(&view, cx, |app| app.settings.tab_position),
        TabPosition::RailOnly
    );
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert!(cx.debug_bounds("session-tab-0").is_none());
    assert!(cx.debug_bounds("session-rail").is_some());
    view.update(cx, |app, _| app.set_tab_position(TabPosition::Top));
    redraw(cx);
    assert!(cx.debug_bounds("session-tab-0").is_some());
}
