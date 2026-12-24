//! Draw › Can't Repeat redoes the last undone change, and stays off when there is nothing to redo.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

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

fn a1(h: &Harness) -> String {
    h.state().session.active().unwrap().wb.active().unwrap().value(CellRef::parse("A1").unwrap()).display()
}

#[test]
fn draw_cant_repeat_redoes_the_last_undone_change_and_is_grey_with_nothing_to_redo() {
    let mut s = crate::support::blank_session();
    s.execute("cell.set", json!({"cell": "A1", "input": "first"})).unwrap();
    let mut h = draw_tab(s);

    let repeat = h.get_by_role_and_label(Role::Button, "Can't Repeat");
    assert!(repeat.accesskit_node().is_disabled(), "nothing to redo yet");
    repeat.click();
    h.run_steps(3);
    assert_eq!(a1(&h), "first", "a disabled press changes nothing");
    assert!(h.state().message.is_none(), "and raises no message: {:?}", h.state().message);

    h.state_mut().run("cell.set", json!({"cell": "A1", "input": "second"})).unwrap();
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(3);
    assert_eq!(a1(&h), "first");

    let repeat = h.get_by_role_and_label(Role::Button, "Can't Repeat");
    assert!(!repeat.accesskit_node().is_disabled(), "there is an undone change to redo");
    repeat.click();
    h.run_steps(3);
    assert_eq!(a1(&h), "second", "the undone change comes back");
    assert!(h.get_by_role_and_label(Role::Button, "Can't Repeat").accesskit_node().is_disabled(), "nothing left to redo");
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
}
