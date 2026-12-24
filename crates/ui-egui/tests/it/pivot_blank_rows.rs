//! PivotTable Design › Blank Rows: insert/remove a blank line after each item of the outer row
//! fields, and keep the per-field setting in xlsx.

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn session_with_pivot() -> Session {
    let mut s = crate::support::blank_session();
    s.execute(
        "range.setValues",
        json!({"range": "A1", "values": [["Region", "Product", "Sales"], ["East", "Apples", 10], ["East", "Pears", 20], ["West", "Apples", 30], ["West", "Pears", 40]]}),
    )
    .unwrap();
    s.execute("insert.pivotTable", json!({"source": "Sheet1!A1:C5", "destination": "Sheet1!D3", "rows": ["Region", "Product"], "values": ["Sales"]}))
        .unwrap();
    s.execute("selection.set", json!({"range": "D4"})).unwrap();
    s
}

fn on_design(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Design".into();
    let mut h = crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)), app, 3);
    h.state_mut().ui.ribbon_tab = "Design".into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, "Design");
    h
}

fn click(h: &mut Harness, label: &str) {
    h.get_by_role_and_label(egui::accesskit::Role::Button, label).click();
    h.run_steps(4);
}

fn column(h: &Harness, offset: u32) -> Vec<String> {
    let d = h.state().session.active().unwrap();
    let sh = d.wb.active().unwrap();
    let r = sh.pivots[0].last_range.unwrap();
    (r.start.row..=r.end.row).map(|row| sh.value(CellRef::new(row, r.start.col + offset)).display()).collect()
}

#[test]
fn blank_rows_menu_inserts_and_removes_blank_lines() {
    let mut h = on_design(session_with_pivot());
    let before = vec!["Row Labels", "East", "Apples", "Pears", "West", "Apples", "Pears", "Grand Total"];
    assert_eq!(column(&h, 0), before);

    click(&mut h, "Blank Rows");
    click(&mut h, "Insert Blank Line after Each Item");
    assert_eq!(column(&h, 0), ["Row Labels", "East", "Apples", "Pears", "", "West", "Apples", "Pears", "", "Grand Total"]);
    let values = column(&h, 1);
    assert_eq!(values, ["Sum of Sales", "30", "10", "20", "", "70", "30", "40", "", "100"]);
    {
        let d = h.state().session.active().unwrap();
        let pt = &d.wb.active().unwrap().pivots[0];
        assert!(pt.rows[0].insert_blank_row);
        assert!(!pt.rows[1].insert_blank_row);
    }

    click(&mut h, "Blank Rows");
    click(&mut h, "Remove Blank Line after Each Item");
    assert_eq!(column(&h, 0), before);
    let d = h.state().session.active().unwrap();
    let pt = &d.wb.active().unwrap().pivots[0];
    assert!(!pt.rows[0].insert_blank_row && !pt.rows[1].insert_blank_row);
}

#[test]
fn blank_rows_setting_survives_xlsx_save_and_open() {
    let mut s = session_with_pivot();
    s.execute("pivot.layout", json!({"blankRows": true})).unwrap();
    let wb = (*s.active().unwrap().wb).clone();
    let bytes = gridcraft_engine::io::save_bytes(&wb, "pivot.xlsx").unwrap();
    let (back, _) = gridcraft_engine::io::open_bytes("pivot.xlsx", &bytes).unwrap();
    let pt = back.sheets.iter().flat_map(|sh| sh.pivots.iter()).find(|p| p.name == "PivotTable1").unwrap();
    assert!(pt.rows[0].insert_blank_row);
    assert!(!pt.rows[1].insert_blank_row);
}
