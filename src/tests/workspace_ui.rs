use crate::app::SiskinApp;
use crate::domain::workspace_ui::{InspectorTab, WorkspaceUi};
use gpui::{AppContext as _, TestAppContext};

#[test]
fn inspector_is_closed_by_default() {
    let ui = WorkspaceUi::default();

    assert_eq!(ui.inspector_tab(), None);
}

#[test]
fn selecting_a_tab_opens_exactly_that_inspector_surface() {
    let mut ui = WorkspaceUi::default();

    ui.open_inspector(InspectorTab::Tasks);
    assert_eq!(ui.inspector_tab(), Some(InspectorTab::Tasks));

    ui.open_inspector(InspectorTab::Changes);
    assert_eq!(ui.inspector_tab(), Some(InspectorTab::Changes));
}

#[test]
fn closing_inspector_removes_the_selected_surface() {
    let mut ui = WorkspaceUi::default();
    ui.open_inspector(InspectorTab::Assistant);

    ui.close_inspector();

    assert_eq!(ui.inspector_tab(), None);
}

#[gpui::test]
fn app_inspector_toggle_opens_assistant_and_preserves_active_pane(cx: &mut TestAppContext) {
    let app = cx.new(SiskinApp::new);
    app.update(cx, |app, _| {
        let pane = app.active_pane;
        app.toggle_inspector();
        assert_eq!(
            app.workspace_ui.inspector_tab(),
            Some(InspectorTab::Assistant)
        );
        assert_eq!(app.active_pane, pane);

        app.toggle_inspector();
        assert_eq!(app.workspace_ui.inspector_tab(), None);
        assert_eq!(app.active_pane, pane);
    });
}
