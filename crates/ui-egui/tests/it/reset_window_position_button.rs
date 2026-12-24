//! View › Reset Window Position: puts the two side-by-side windows back into equal halves, stays
//! grey otherwise, and leaves the workbook and undo history alone.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn view_harness() -> Harness {
    let mut app = crate::common::app(crate::support::blank_session());
    app.native_windows = true;
    app.ui.ribbon_tab = "View".into();
    let mut h = crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)), app, 4);
    h.state_mut().ui.ribbon_tab = "View".into();
    h.run_steps(3);
    h
}

#[test]
fn reset_window_position_puts_the_two_side_by_side_windows_back_in_equal_halves_without_editing() {
    let mut h = view_harness();
    let reset = h.get_by_role_and_label(Role::Button, "Reset Window Position");
    assert!(reset.accesskit_node().is_disabled(), "with one window there is no side-by-side pair to reset");
    reset.click();
    h.run_steps(2);
    assert!(h.state().arrange_windows.is_none(), "a disabled press arranges nothing");

    let before_wb = h.state().session.active().unwrap().wb.clone();
    let (before_revision, before_undo, before_dirty) = {
        let d = h.state().session.active().unwrap();
        (d.revision, d.undo.len(), d.is_dirty())
    };
    let first = h.state().session.active_window().unwrap();
    h.get_by_role_and_label(Role::Button, "View Side by Side").click();
    h.run_steps(4);
    let second = h.state().session.active_window().unwrap();
    assert_ne!(first, second);
    assert_eq!(h.state().session.windows().len(), 2);
    assert_eq!(h.state().arrange_windows.as_ref().map(|(a, _)| a.as_str()), Some("vertical"));

    // As if the user moved or resized the two native windows away from equal halves: the pair is
    // still shown side by side, but no layout is pending.
    h.state_mut().arrange_windows = None;
    let reset = h.get_by_role_and_label(Role::Button, "Reset Window Position");
    assert!(!reset.accesskit_node().is_disabled(), "two windows side by side enable Reset Window Position");
    reset.click();
    h.run_steps(3);
    let (arrange, windows) = h.state().arrange_windows.clone().expect("Reset Window Position arranges the native windows");
    assert_eq!(arrange, "vertical", "equal halves side by side");
    assert_eq!(windows.len(), 2);
    assert!(windows.contains(&first) && windows.contains(&second), "{windows:?}");
    assert_eq!(Some(windows[0]), h.state().session.active_window(), "the active window comes first, as Arrange All does");

    let d = h.state().session.active().unwrap();
    assert!(std::sync::Arc::ptr_eq(&d.wb, &before_wb), "resetting the windows did not change the workbook");
    assert_eq!(d.revision, before_revision, "no new revision");
    assert_eq!(d.undo.len(), before_undo, "no undo step");
    assert_eq!(d.is_dirty(), before_dirty, "no unsaved change");
    assert!(h.state().message.is_none(), "{:?}", h.state().message);

    // Arranging another way ends the side-by-side pair, so the button goes grey again.
    h.state_mut().run("view.arrangeAll", json!({"arrange": "horizontal"})).unwrap();
    h.run_steps(3);
    assert!(h.get_by_role_and_label(Role::Button, "Reset Window Position").accesskit_node().is_disabled());
}
