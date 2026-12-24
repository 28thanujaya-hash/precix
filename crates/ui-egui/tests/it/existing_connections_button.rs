//! Data › Existing Connections: the ribbon button opens a window listing imported sources with
//! where each is on the sheets, Go To, and Refresh from its source file.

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
fn existing_connections_lists_the_source_and_its_refresh_and_go_to_buttons_work() {
    let dir = std::env::temp_dir().join(format!("gridcraft-existing-connections-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("customers.csv");
    std::fs::write(&csv, "Name,Qty\nA,1\n").unwrap();
    let path = csv.to_string_lossy().to_string();
    let mut session = crate::support::blank_session();
    let imported = session.execute("data.fromTextCsv", json!({"path": path})).unwrap();
    let sheet_name = imported["sheet"].as_str().unwrap().to_string();
    let table = session.doc().unwrap().wb.active().unwrap().tables[0].name.clone();
    session.execute("selection.set", json!({"cell": "A1"})).unwrap();

    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Data".into();
    let mut h = wide(app);
    h.get_by_role_and_label(Role::Button, "Existing Connections").click();
    h.run_steps(3);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("existingConnections"));
    h.get_by_label(&table);
    h.get_by_label(&format!("{sheet_name}!A1:B2"));

    std::fs::write(&csv, "Name,Qty\nA,7\n").unwrap();
    h.get_by_role_and_label(Role::Button, "Refresh").click();
    h.run_steps(4);
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
    let sheet = h.state().session.active().unwrap().wb.active().unwrap();
    assert_eq!(sheet.value(CellRef::parse("B2").unwrap()), Value::Number(7.0));

    h.get_by_role_and_label(Role::Button, "Go To").click();
    h.run_steps(3);
    assert!(h.state().dialog.is_none(), "Go To returns to the sheet");
    assert_eq!(h.state().session.active().unwrap().wb.active().unwrap().name, sheet_name);
    assert_eq!(h.state().session.active().unwrap().selection.active, CellRef::parse("A1").unwrap());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn existing_connections_lists_only_tables_that_came_from_a_file() {
    let dir = std::env::temp_dir().join(format!("gridcraft-existing-connections-only-files-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("customers.csv");
    std::fs::write(&csv, "Name,Qty\nA,1\n").unwrap();
    let path = csv.to_string_lossy().to_string();
    let mut session = crate::support::blank_session();
    let imported = session.execute("data.fromTextCsv", json!({"path": path})).unwrap();
    let sheet_name = imported["sheet"].as_str().unwrap().to_string();
    let imported_table = session.doc().unwrap().wb.active().unwrap().tables[0].name.clone();
    // A plain worksheet table is not an imported connection.
    session.execute("range.setValues", json!({"range": "D1", "values": [["Plain", "Qty"], ["x", 1]]})).unwrap();
    session.execute("insert.table", json!({"range": "D1:E2", "header": true, "name": "ManualOnlyTable"})).unwrap();
    let all = session.execute("data.queriesConnections", json!({})).unwrap();
    assert_eq!(all.as_array().map(Vec::len), Some(2), "the command still reports every table");
    session.execute("selection.set", json!({"cell": "A1"})).unwrap();

    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Data".into();
    let mut h = wide(app);
    h.get_by_role_and_label(Role::Button, "Existing Connections").click();
    h.run_steps(3);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("existingConnections"));
    h.get_by_label(&imported_table);
    h.get_by_label(&format!("{sheet_name}!A1:B2"));
    assert!(h.query_by_label("ManualOnlyTable").is_none(), "a plain table is not listed as a connection");
    let _ = std::fs::remove_dir_all(&dir);
}
