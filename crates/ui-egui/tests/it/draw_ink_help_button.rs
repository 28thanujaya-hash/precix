//! Draw › Ink Help opens the in-app drawing help and closes with Esc.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn draw_tab(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Draw".into();
    // Wide enough for the whole tab, so the button is on the card.
    let mut h = crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)), app, 3);
    h.state_mut().ui.ribbon_tab = "Draw".into();
    h.run_steps(3);
    h
}

#[test]
fn draw_ink_help_opens_the_in_app_help_and_closes() {
    let mut h = draw_tab(crate::support::blank_session());

    h.get_by_role_and_label(Role::Button, "Ink Help").click();
    h.run_steps(4);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("inkHelp"), "the drawing help opens");
    assert!(h.query_by_label_contains("whole stroke it touches").is_some(), "the help text is shown");

    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(h.state().dialog.is_none(), "Esc closes the help");
    assert!(h.query_by_label_contains("whole stroke it touches").is_none(), "the help is gone");
}
