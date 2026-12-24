//! Table Design › Refresh: growing a table makes room safely, keeps totals and user columns,
//! respects a missing header row, and importing a file stays one undo step.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use gridcraft_engine::model::{Cell, Formula, TableColumn, TotalsFn};
use serde_json::json;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gridcraft-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn blank() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn import_csv(s: &mut Session, path: &Path) -> String {
    let out = s.execute("data.fromTextCsv", json!({"path": path.to_string_lossy()})).unwrap();
    assert!(out["rows"].as_u64().is_some());
    s.doc().unwrap().wb.active().unwrap().tables[0].name.clone()
}

fn refresh(s: &mut Session, table: &str) -> Result<serde_json::Value, gridcraft_engine::EngineError> {
    s.execute("table.refresh", json!({"table": table}))
}

fn at(a1: &str) -> CellRef {
    CellRef::parse(a1).unwrap()
}

fn value(s: &Session, a1: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(at(a1))
}

#[test]
fn refresh_grows_by_shifting_cells_below_only_in_the_tables_columns() {
    let dir = temp_dir("table-refresh-room");
    let csv = dir.join("items.csv");
    std::fs::write(&csv, "Item,Price\nA,10\n").unwrap();
    let mut s = blank();
    let table = import_csv(&mut s, &csv);

    // Put things under and beside the table; A4 is below in a table column, C4 is outside them.
    s.execute("cell.set", json!({"cell": "A4", "input": "below"})).unwrap();
    s.execute("cell.set", json!({"cell": "C4", "input": "outside"})).unwrap();
    s.execute("cell.set", json!({"cell": "D4", "input": "=A4"})).unwrap();
    s.execute("review.newComment", json!({"cell": "A4", "text": "note"})).unwrap();

    std::fs::write(&csv, "Item,Price\nA,11\nB,20\nC,30\n").unwrap();
    refresh(&mut s, &table).unwrap();

    assert_eq!(value(&s, "A4"), Value::text("C"));
    assert_eq!(value(&s, "B4"), Value::Number(30.0));
    assert_eq!(value(&s, "A6"), Value::text("below"), "cells below the table move down");
    assert_eq!(value(&s, "C4"), Value::text("outside"), "columns outside the table stay put");
    assert_eq!(value(&s, "D4"), Value::text("below"), "a formula reading a moved cell follows it");
    let sh = s.doc().unwrap().wb.active().unwrap();
    assert!(sh.comments.contains_key(&at("A6")), "a comment follows its cell");
    assert!(!sh.comments.contains_key(&at("A4")));
    assert_eq!(sh.tables[0].range.a1(), "A1:B4");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn refresh_refuses_to_grow_through_a_merge_and_changes_nothing() {
    let dir = temp_dir("table-refresh-merge");
    let csv = dir.join("items.csv");
    std::fs::write(&csv, "Item,Price\nA,10\n").unwrap();
    let mut s = blank();
    let table = import_csv(&mut s, &csv);

    s.execute("cell.set", json!({"cell": "A4", "input": "merged"})).unwrap();
    s.execute("home.mergeCenter", json!({"range": "A4:B4"})).unwrap();
    std::fs::write(&csv, "Item,Price\nA,11\nB,20\n").unwrap();
    let err = refresh(&mut s, &table).unwrap_err().to_string();
    assert!(err.to_lowercase().contains("merge"), "{err}");
    assert_eq!(value(&s, "A2"), Value::text("A"), "the old table is untouched");
    assert_eq!(value(&s, "B2"), Value::Number(10.0));
    assert_eq!(value(&s, "A4"), Value::text("merged"));
    assert_eq!(s.doc().unwrap().wb.active().unwrap().tables[0].range.a1(), "A1:B2");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn refresh_keeps_the_totals_row_below_the_new_data() {
    let dir = temp_dir("table-refresh-totals");
    let csv = dir.join("items.csv");
    std::fs::write(&csv, "Item,Qty\nA,1\nB,2\n").unwrap();
    let mut s = blank();
    let table = import_csv(&mut s, &csv);
    s.execute("table.totalRow", json!({"table": &table, "on": true})).unwrap();
    s.execute("table.totalFunction", json!({"table": &table, "column": "Qty", "function": "sum"})).unwrap();
    assert_eq!(value(&s, "B4"), Value::Number(3.0));

    std::fs::write(&csv, "Item,Qty\nA,1\nB,2\nC,3\n").unwrap();
    refresh(&mut s, &table).unwrap();
    let sh = s.doc().unwrap().wb.active().unwrap();
    let t = &sh.tables[0];
    assert!(t.totals_row);
    assert_eq!(t.range.a1(), "A1:B5");
    assert_eq!(t.columns[0].totals_label.as_deref(), Some("Total"));
    assert_eq!(t.columns[1].totals, TotalsFn::Sum);
    assert_eq!(sh.value(at("A5")), Value::text("Total"));
    assert_eq!(sh.value(at("B5")), Value::Number(6.0));
    let f = sh.cell(at("B5")).and_then(|c| c.formula.clone()).expect("totals formula");
    assert!(f.text.contains("SUBTOTAL"), "{}", f.text);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn refresh_matches_columns_by_name_and_keeps_calculated_user_columns() {
    let dir = temp_dir("table-refresh-columns");
    let csv = dir.join("items.csv");
    std::fs::write(&csv, "Item,Price\nA,10\nB,20\n").unwrap();
    let mut s = blank();
    let table = import_csv(&mut s, &csv);
    let table_formula = format!("{table}[@Price]*2");
    {
        let d = s.doc_mut().unwrap();
        let wb = Arc::make_mut(&mut d.wb);
        let si = wb.active_sheet();
        let sh = Arc::make_mut(&mut wb.sheets[si]);
        let t = &mut sh.tables[0];
        t.columns[1].unique_name = Some("PriceKey".into());
        t.range.end.col = 2;
        t.columns.push(TableColumn {
            name: "Double".into(),
            totals: TotalsFn::None,
            totals_label: None,
            formula: Some("[@Price]*2".into()),
            unique_name: None,
            query_field_id: None,
            xml: None,
        });
        let head_style = sh.style_id(at("C1"));
        sh.set_cell(at("C1"), Cell { value: Value::text("Double"), style: head_style, ..Default::default() });
        for row in [1u32, 2] {
            let c = CellRef::new(row, 2);
            let style = sh.style_id(c);
            sh.set_cell(c, Cell { formula: Some(Arc::new(Formula::new(&table_formula))), style, ..Default::default() });
        }
    }

    // A new file column in the middle shifts the old Price column and must not inherit settings
    // by position; the user's calculated column stays on the right and fills the new row.
    std::fs::write(&csv, "Item,Tax,Price\nA,1,11\nB,2,22\nC,3,33\n").unwrap();
    refresh(&mut s, &table).unwrap();
    let sh = s.doc().unwrap().wb.active().unwrap();
    let t = &sh.tables[0];
    let names: Vec<&str> = t.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Item", "Tax", "Price", "Double"]);
    assert_eq!(t.range.a1(), "A1:D4");
    assert!(t.columns[1].formula.is_none() && t.columns[1].unique_name.is_none(), "a new column keeps no old settings");
    assert_eq!(t.columns[2].unique_name.as_deref(), Some("PriceKey"), "Price matched by name keeps its settings");
    assert_eq!(t.columns[3].formula.as_deref(), Some("[@Price]*2"));
    assert_eq!(sh.value(at("B2")), Value::Number(1.0));
    assert_eq!(sh.value(at("C2")), Value::Number(11.0));
    assert_eq!(sh.value(at("D2")), Value::Number(22.0));
    assert_eq!(sh.value(at("D3")), Value::Number(44.0));
    assert_eq!(sh.value(at("D4")), Value::Number(66.0), "the calculated formula fills the new row");
    assert!(sh.cell(at("D4")).is_some_and(|c| c.formula.is_some()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn refresh_keeps_a_table_without_a_header_row_headerless() {
    let dir = temp_dir("table-refresh-headerless");
    let csv = dir.join("items.csv");
    std::fs::write(&csv, "Item,Price\nA,10\nB,20\n").unwrap();
    let mut s = blank();
    let table = import_csv(&mut s, &csv);
    {
        let d = s.doc_mut().unwrap();
        let wb = Arc::make_mut(&mut d.wb);
        let si = wb.active_sheet();
        let sh = Arc::make_mut(&mut wb.sheets[si]);
        let t = &mut sh.tables[0];
        t.header_row = false;
        t.range.start.row = 1;
    }
    std::fs::write(&csv, "Item,Price\nX,9\nY,8\n").unwrap();
    refresh(&mut s, &table).unwrap();
    let sh = s.doc().unwrap().wb.active().unwrap();
    assert!(!sh.tables[0].header_row);
    assert_eq!(sh.tables[0].range.a1(), "A2:B3");
    assert_eq!(sh.value(at("A2")), Value::text("X"), "the file's header row is not written into the data");
    assert_eq!(sh.value(at("B2")), Value::Number(9.0));
    assert_eq!(sh.value(at("A3")), Value::text("Y"));
    assert_eq!(sh.value(at("B3")), Value::Number(8.0));
    assert_eq!(sh.value(at("A1")), Value::text("Item"), "the header row above the table is left alone");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn importing_a_file_with_its_source_path_is_one_undo_step() {
    let dir = temp_dir("table-refresh-import-undo");
    let csv = dir.join("items.csv");
    std::fs::write(&csv, "Item,Price\nA,10\n").unwrap();
    let mut s = blank();
    let sheets = s.doc().unwrap().wb.sheets.len();
    s.execute("data.fromTextCsv", json!({"path": csv.to_string_lossy()})).unwrap();
    let d = s.doc().unwrap();
    assert_eq!(d.wb.sheets.len(), sheets + 1);
    assert!(d.wb.active().unwrap().tables[0].source_path.is_some());
    s.execute("edit.undo", json!({})).unwrap();
    let d = s.doc().unwrap();
    assert_eq!(d.wb.sheets.len(), sheets, "one Undo removes the whole import");
    assert!(d.wb.sheets.iter().all(|sh| sh.tables.is_empty()));
    let _ = std::fs::remove_dir_all(&dir);
}
