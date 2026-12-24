//! Automate › New Script opens the present step editor on a new, empty draft.

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable as _;
use gridcraft_ui_egui::SheetApp;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn automate_harness() -> Harness {
    let mut app = crate::common::app(crate::support::blank_session());
    app.ui.ribbon_tab = "Automate".into();
    let mut h = crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)), app, 3);
    h.state_mut().ui.ribbon_tab = "Automate".into();
    h.run_steps(3);
    h
}

#[test]
fn new_script_opens_the_editor_on_an_empty_draft() {
    let mut h = automate_harness();
    h.get_by_role_and_label(Role::Button, "New Script").click();
    h.run_steps(4);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("macroEditor"));
    let ed = h.state().macros.editor.as_ref().expect("the editor opens");
    assert!(ed.draft.steps.is_empty(), "the new script starts empty");
    assert!(ed.saved_as.is_none() && ed.dirty, "it is a new, unsaved draft");
    assert!(ed.draft.inputs.len() <= 1, "only the default input is present");
    assert!(h.state().session.active().is_some_and(|d| d.wb.macros.is_empty()), "nothing is saved until the person saves");
}
