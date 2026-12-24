//! Data › Recent Sources: the ribbon button lists the files imported last, newest first, and
//! clicking one imports it again; a deleted file gives a plain message.

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn wide(app: SheetApp) -> Harness {
    crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)), app, 4)
}

#[test]
fn recent_sources_lists_imports_and_imports_the_chosen_file_again() {
    let dir = std::env::temp_dir().join(format!("gridcraft-recent-sources-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let first = dir.join("first.csv");
    let second = dir.join("second.csv");
    std::fs::write(&first, "Name,Qty\nA,1\n").unwrap();
    std::fs::write(&second, "Name,Qty\nB,2\n").unwrap();
    let first_path = first.to_string_lossy().to_string();
    let second_path = second.to_string_lossy().to_string();

    let mut session = crate::support::blank_session();
    session.execute("data.fromTextCsv", json!({"path": first_path})).unwrap();
    session.execute("data.fromTextCsv", json!({"path": second_path})).unwrap();
    assert_eq!(&session.prefs.recent_sources[..2], [second_path.as_str(), first_path.as_str()]);

    // Change the file on disk; clicking its Recent Sources entry reads the new contents.
    std::fs::write(&second, "Name,Qty\nB,9\n").unwrap();
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Data".into();
    let mut h = wide(app);
    let before = h.state().session.active().unwrap().wb.sheets.len();
    h.get_by_role_and_label(Role::Button, "Recent Sources").click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, &second_path).click();
    h.run_steps(4);
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
    let sheet = h.state().session.active().unwrap().wb.active().unwrap();
    assert_eq!(sheet.value(CellRef::parse("A1").unwrap()), Value::text("Name"));
    assert_eq!(sheet.value(CellRef::parse("B2").unwrap()), Value::Number(9.0));
    assert_eq!(h.state().session.active().unwrap().wb.sheets.len(), before + 1, "the click imported into a new sheet");

    // A file that is gone says so in plain words.
    std::fs::remove_file(&second).unwrap();
    h.get_by_role_and_label(Role::Button, "Recent Sources").click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, &second_path).click();
    h.run_steps(4);
    let message = h.state().message.as_ref().map(|(_, m)| m.as_str()).unwrap_or_default();
    assert!(message.contains("no longer there"), "{message}");
    assert!(!message.contains("os error") && !message.contains("No such file"), "{message}");

    let _ = std::fs::remove_dir_all(&dir);
}
