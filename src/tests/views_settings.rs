use super::views::{read, redraw, window};
use crate::{domain::Action, settings::ShellKind, theme::ThemeId};
use gpui::TestAppContext;

#[gpui::test]
fn a_failed_save_is_visible_on_the_settings_page(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_keystrokes("ctrl-,");
    redraw(cx);
    assert!(cx.debug_bounds("settings-save-error").is_none());
    view.update(cx, |app, _| {
        app.save_error = Some("磁盘只读".to_string());
    });
    redraw(cx);
    assert!(cx.debug_bounds("settings-save-error").is_some());
}

#[gpui::test]
fn menu_shell_action_updates_new_sessions_and_displayed_tab(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    view.update(cx, |app, _| {
        super::views::set_page(app, "settings");
        app.dispatch(Action::SetShell(ShellKind::Bash))
    });
    // 已运行的会话保留自己的进程，改的是新建会话的默认值。
    assert_eq!(read(&view, cx, |app| app.settings.shell), ShellKind::Bash);
    view.update(cx, |app, _| app.new_session());
    assert_eq!(read(&view, cx, |app| app.sessions.len()), 2);
    assert_eq!(read(&view, cx, |app| app.session().kind), ShellKind::Bash);
    assert_eq!(read(&view, cx, super::views::page), "terminal");
}

#[gpui::test]
fn palette_theme_actions_select_the_new_presets(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    for theme in [ThemeId::CatppuccinMocha, ThemeId::TokyoNight, ThemeId::Moss] {
        view.update(cx, |app, _| {
            app.dispatch(Action::SetTheme(theme));
        });
        assert_eq!(read(&view, cx, |app| app.theme().id), theme);
        assert_eq!(read(&view, cx, |app| app.theme().dark), theme.is_dark());
    }
    // 点选之后再切模式，预设固定即解除，回到按模式解析。
    view.update(cx, |app, _| {
        app.dispatch(Action::CycleThemeMode);
    });
    assert_eq!(read(&view, cx, |app| app.theme().id), ThemeId::Graphite);
}
