//! Automate › View Scripts opens the present list with the workbook's scripts, where they can be
//! run and deleted (asking first, as before).

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn automate_harness() -> Harness {
    let mut session = crate::support::blank_session();
    session
        .execute("automate.newScript", json!({"name": "Mark", "commands": [{"command": "cell.set", "params": {"cell": "D4", "input": "script"}}]}))
        .unwrap();
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Automate".into();
    let mut h = crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)), app, 3);
    h.state_mut().ui.ribbon_tab = "Automate".into();
    h.run_steps(3);
    h
}

fn value(h: &Harness, cell: &str) -> Value {
    h.state().session.active().and_then(|d| d.wb.active().map(|s| s.value(CellRef::parse(cell).unwrap_or_default()))).unwrap_or_default()
}

#[test]
fn view_scripts_lists_runs_and_deletes_the_workbooks_scripts() {
    let mut h = automate_harness();
    h.get_by_role_and_label(Role::Button, "View Scripts").click();
    h.run_steps(3);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("macros"));
    h.get_by_label("Mark    (script, 1 step)").click();
    h.run_steps(2);
    assert_eq!(h.state().dialog.as_ref().unwrap().values["kind"], json!("script"));
    h.get_by_label("Run").click();
    h.run_steps(3);
    assert_eq!(value(&h, "D4"), Value::Text("script".into()));

    // Delete still asks the same question, and its answer removes the script.
    h.state_mut().open_dialog("macros", json!({}));
    h.run_steps(3);
    h.get_by_label("Mark    (script, 1 step)").click();
    h.run_steps(2);
    h.get_by_label("Delete").click();
    h.run_steps(2);
    assert!(h.state().macros.question.as_ref().is_some_and(|q| q.text.contains("script “Mark”")));
    h.get_all_by_label("Delete").last().expect("the question's Delete").click();
    h.run_steps(3);
    assert!(h.query_by_label("Mark    (script, 1 step)").is_none());
    assert!(h.state_mut().session.execute("automate.allScripts", json!({})).unwrap().as_array().unwrap().is_empty());
}
