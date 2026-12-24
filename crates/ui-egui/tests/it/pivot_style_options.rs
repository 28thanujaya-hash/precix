//! PivotTable Design › Style Options: Row Headers, Column Headers, Banded Rows and Banded Columns
//! toggle their setting and the report's look, and survive saving to xlsx and reopening.

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::Style;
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

fn cell_style(h: &Harness, cell: &str) -> Style {
    let d = h.state().session.active().unwrap();
    let wb = &d.wb;
    let sh = wb.active().unwrap();
    wb.styles.get(sh.style_id(CellRef::parse(cell).unwrap())).clone()
}

#[test]
fn style_options_buttons_toggle_the_setting_and_the_look() {
    for (label, field, cell) in [
        ("Row Headers", "row_headers", "D4"),
        ("Column Headers", "column_headers", "D3"),
        ("Banded Rows", "banded_rows", "E4"),
        ("Banded Columns", "banded_columns", "D4"),
    ] {
        let mut h = on_design(session_with_pivot());
        let pivot = |h: &Harness| {
            let d = h.state().session.active().unwrap();
            d.wb.active().unwrap().pivots[0].clone()
        };
        let read = |p: &gridcraft_engine::model::PivotTable| match field {
            "row_headers" => p.row_headers,
            "column_headers" => p.column_headers,
            "banded_rows" => p.banded_rows,
            _ => p.banded_columns,
        };
        let before_on = read(&pivot(&h));
        let before_style = cell_style(&h, cell);

        click(&mut h, label);
        assert_eq!(read(&pivot(&h)), !before_on, "{label} ({field}) flips the setting");
        let after_style = cell_style(&h, cell);
        assert_ne!(after_style, before_style, "{label} changes the look of {cell}");

        click(&mut h, label);
        assert_eq!(read(&pivot(&h)), before_on, "{label} ({field}) flips back");
        assert_eq!(cell_style(&h, cell), before_style, "{label} restores the look of {cell}");
    }
}

#[test]
fn style_options_save_to_xlsx_and_reopen() {
    let mut s = session_with_pivot();
    s.execute("pivot.layout", json!({"rowHeaders": false, "columnHeaders": false, "bandedRows": true, "bandedColumns": true})).unwrap();
    let wb = (*s.active().unwrap().wb).clone();
    let bytes = gridcraft_engine::io::save_bytes(&wb, "pivot.xlsx").unwrap();
    let (back, _) = gridcraft_engine::io::open_bytes("pivot.xlsx", &bytes).unwrap();
    let pt = back.sheets.iter().flat_map(|sh| sh.pivots.iter()).find(|p| p.name == "PivotTable1").unwrap();
    assert!(!pt.row_headers);
    assert!(!pt.column_headers);
    assert!(pt.banded_rows);
    assert!(pt.banded_columns);
}
