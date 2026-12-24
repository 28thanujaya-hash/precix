//! Home › Office Clipboard opens the Clipboard pane with in-memory copies and cuts, newest first.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn session() -> Session {
    let mut s = crate::support::blank_session();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Name", "Score"], ["Ada", 42], ["Bob", 7], ["Second", "Ten"]]})).unwrap();
    s.execute("cell.set", json!({"cell": "B2", "input": "=21*2"})).unwrap();
    s.execute("home.formatCells", json!({"range": "A1:B2", "style": {"font": {"bold": true}}})).unwrap();
    s
}

fn on_home(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Home".into();
    let size = egui::vec2(6000.0, 800.0);
    let mut h = crate::common::harness_with(crate::common::builder().with_size(size), app, 3);
    h.state_mut().ui.ribbon_tab = "Home".into();
    h.run_steps(3);
    h
}

fn click_ribbon(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no ribbon button {label:?}"))
        .click();
    h.run_steps(4);
}

fn click_button(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn value(h: &Harness, cell: &str) -> Value {
    h.state().session.active().unwrap().wb.active().unwrap().value(CellRef::parse(cell).unwrap())
}

fn bold(h: &Harness, cell: &str) -> bool {
    let d = h.state().session.doc().unwrap();
    let sh = d.wb.active().unwrap();
    d.wb.styles.get(sh.style_id(CellRef::parse(cell).unwrap())).font.bold
}

fn formula(h: &Harness, cell: &str) -> Option<String> {
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    sh.cell(CellRef::parse(cell).unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone())
}

fn entries(h: &mut Harness) -> Vec<serde_json::Value> {
    h.state_mut().run("officeClipboard.list", json!({})).unwrap()["entries"].as_array().cloned().unwrap_or_default()
}

#[test]
fn office_clipboard_button_opens_and_closes_the_pane() {
    let mut h = on_home(session());
    assert_ne!(h.state().grid.pane.as_deref(), Some("officeClipboard"));
    click_ribbon(&mut h, "Office Clipboard");
    assert_eq!(h.state().grid.pane.as_deref(), Some("officeClipboard"));
    assert!(h.query_by_label("Clipboard").is_some());
    for label in ["Paste All", "Clear All"] {
        let button = h.get_by_role_and_label(Role::Button, label);
        assert!(button.accesskit_node().is_disabled(), "{label} is grey while the list is empty");
    }
    click_ribbon(&mut h, "Office Clipboard");
    assert!(h.state().grid.pane.is_none());
    assert!(h.query_by_label("Paste All").is_none(), "closing the pane removes its contents");
}

#[test]
fn office_clipboard_entry_pastes_values_formulas_and_formats_in_one_undo_step() {
    let mut h = on_home(session());
    h.state_mut().run("edit.copy", json!({"range": "A1:B2"})).unwrap();
    click_ribbon(&mut h, "Office Clipboard");
    assert_eq!(entries(&mut h).len(), 1);

    h.state_mut().run("selection.set", json!({"cell": "D4"})).unwrap();
    let before = h.state().session.doc().unwrap().undo.len();
    click_button(&mut h, "Name  Score Ada  42");
    assert_eq!(value(&h, "D4"), Value::text("Name"));
    assert_eq!(value(&h, "E4"), Value::text("Score"));
    assert_eq!(value(&h, "D5"), Value::text("Ada"));
    assert_eq!(value(&h, "E5"), Value::number(42.0));
    assert_eq!(formula(&h, "E5").as_deref(), Some("21*2"));
    assert!(bold(&h, "E5"), "the copy keeps its formats");
    assert_eq!(h.state().session.doc().unwrap().undo.len(), before + 1);

    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(value(&h, "D4"), Value::Empty);
    assert_eq!(value(&h, "E5"), Value::Empty);
}

#[test]
fn office_clipboard_removes_entries_pastes_all_and_clears() {
    let mut h = on_home(session());
    h.state_mut().run("edit.copy", json!({"range": "A1:B2"})).unwrap();
    h.state_mut().run("range.setValues", json!({"range": "C1", "values": [["Second", "Ten"], ["Bob", 7]]})).unwrap();
    h.state_mut().run("edit.cut", json!({"range": "C1:D2"})).unwrap();
    h.state_mut().run("edit.copy", json!({"range": "C1:D2"})).unwrap();
    click_ribbon(&mut h, "Office Clipboard");
    assert_eq!(entries(&mut h).len(), 2);
    assert_eq!(entries(&mut h)[0]["range"], "C1:D2", "newest first");
    assert_eq!(entries(&mut h)[1]["range"], "A1:B2");

    h.state_mut().run("selection.set", json!({"cell": "F2"})).unwrap();
    let before = h.state().session.doc().unwrap().undo.len();
    click_button(&mut h, "Paste All");
    assert_eq!(value(&h, "F2"), Value::text("Second"));
    assert_eq!(value(&h, "G2"), Value::text("Ten"));
    assert_eq!(value(&h, "F3"), Value::text("Bob"));
    assert_eq!(value(&h, "G3"), Value::number(7.0));
    assert_eq!(value(&h, "F4"), Value::text("Name"));
    assert_eq!(value(&h, "G4"), Value::text("Score"));
    assert_eq!(value(&h, "F5"), Value::text("Ada"));
    assert_eq!(value(&h, "G5"), Value::number(42.0));
    assert_eq!(h.state().session.doc().unwrap().undo.len(), before + 1, "Paste All is one undo step");
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(value(&h, "F2"), Value::Empty);
    assert_eq!(value(&h, "G5"), Value::Empty);

    click_button(&mut h, "Remove");
    assert_eq!(entries(&mut h).len(), 1);
    assert_eq!(entries(&mut h)[0]["range"], "A1:B2");
    assert!(h.query_by_label("Second  Ten Bob  7").is_none());
    assert!(h.query_by_label("Name  Score Ada  42").is_some());

    click_button(&mut h, "Clear All");
    assert!(entries(&mut h).is_empty());
    for label in ["Paste All", "Clear All"] {
        assert!(h.get_by_role_and_label(Role::Button, label).accesskit_node().is_disabled(), "{label} is grey when empty");
    }
}

#[test]
fn office_clipboard_keeps_one_entry_for_a_repeated_copy_and_at_most_24() {
    let mut h = on_home(crate::support::blank_session());
    for i in 1..=25 {
        h.state_mut().run("cell.set", json!({"cell": format!("A{i}"), "input": format!("v{i}")})).unwrap();
    }
    h.state_mut().run("edit.copy", json!({"range": "A1"})).unwrap();
    h.state_mut().run("edit.copy", json!({"range": "A1"})).unwrap();
    assert_eq!(entries(&mut h).len(), 1, "the same copy twice in a row keeps one entry");

    for i in 2..=25 {
        h.state_mut().run("edit.copy", json!({"range": format!("A{i}")})).unwrap();
    }
    let list = entries(&mut h);
    assert_eq!(list.len(), 24);
    assert_eq!(list[0]["range"], "A25");
    assert_eq!(list[23]["range"], "A2");
}
