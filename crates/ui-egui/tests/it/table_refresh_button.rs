//! Table Design › Refresh: the ribbon button reads an imported table's source file again, updates
//! the table in one undo step, and is grey for a table that has no source file.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn wide(app: SheetApp) -> Harness {
    crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)), app, 4)
}

#[test]
fn table_design_refresh_reads_the_source_file_again_in_one_undo_step() {
    let dir = std::env::temp_dir().join(format!("gridcraft-table-refresh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("prices.csv");
    std::fs::write(&csv, "Item,Price\nA,10\n").unwrap();
    let path = csv.to_string_lossy().to_string();
    let mut session = crate::support::blank_session();
    session.execute("data.fromTextCsv", json!({"path": path})).unwrap();
    session.execute("selection.set", json!({"cell": "A1"})).unwrap();

    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Table Design".into();
    let mut h = wide(app);
    std::fs::write(&csv, "Item,Price\nA,25\n").unwrap();
    h.get_by_role_and_label(Role::Button, "Refresh").click();
    h.run_steps(4);
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
    let value = |h: &Harness| h.state().session.active().unwrap().wb.active().unwrap().value(CellRef::parse("B2").unwrap());
    assert_eq!(value(&h), Value::Number(25.0));

    h.state_mut().run("edit.undo", json!({})).unwrap();
    assert_eq!(value(&h), Value::Number(10.0), "one Undo takes back the whole refresh");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn table_design_refresh_is_grey_without_a_source_file() {
    let mut session = crate::support::blank_session();
    session.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Qty"], ["A", 1]]})).unwrap();
    session.execute("insert.table", json!({"range": "A1:B2", "header": true})).unwrap();
    session.execute("selection.set", json!({"cell": "A1"})).unwrap();
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Table Design".into();
    let h = wide(app);
    assert!(h.get_by_role_and_label(Role::Button, "Refresh").accesskit_node().is_disabled());
}
