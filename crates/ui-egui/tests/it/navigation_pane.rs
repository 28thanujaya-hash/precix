//! The View tab's Navigation button toggles the Navigation pane: it lists every visible sheet and
//! what belongs to each, goes to an entry on another sheet, filters as text is typed and closes.

use std::io::Cursor;

use egui::Event;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn tiny_png() -> String {
    let image = image::RgbaImage::from_pixel(2, 2, image::Rgba([40, 120, 200, 255]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    gridcraft_engine::io::base64_encode(&bytes.into_inner())
}

fn fixture() -> Session {
    let mut s = crate::support::blank_session();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Region", "Sales"], ["East", 10], ["West", 20]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "name": "SalesTable"})).unwrap();
    s.execute("insert.chart", json!({"range": "A1:B3", "type": "column", "at": "D2"})).unwrap();
    s.execute("insert.shape", json!({"kind": "rectangle", "at": "D10", "width": 60, "height": 40})).unwrap();
    s.execute("insert.picture", json!({"base64": tiny_png(), "at": "H2", "width": 40, "height": 40})).unwrap();
    s.execute("insert.pivotTable", json!({"source": "Sheet1!A1:B3", "destination": "Sheet1!D18", "rows": ["Region"], "values": ["Sales"]})).unwrap();
    s.execute("formulas.defineName", json!({"name": "SalesName", "refersTo": "=Sheet1!$A$2:$B$3"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Other"})).unwrap();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Qty"], ["A", 1], ["B", 2]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "name": "OtherTable"})).unwrap();
    s.execute("formulas.defineName", json!({"name": "OtherName", "refersTo": "=Other!$A$2:$B$3", "scope": "Other"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Secret"})).unwrap();
    s.execute("sheet.hide", json!({"sheet": "Secret"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s.execute("selection.set", json!({"cell": "A1"})).unwrap();
    s
}

fn on_view(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "View".into();
    let size = egui::vec2(6000.0, 800.0);
    let mut h = crate::common::harness_with(crate::common::builder().with_size(size), app, 3);
    h.state_mut().ui.ribbon_tab = "View".into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, "View");
    h
}

fn click(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn type_search(h: &mut Harness, text: &str) {
    let field = h.get_by_role_and_label(Role::TextInput, "Search").rect();
    h.input_mut().events.push(Event::PointerMoved(field.center()));
    h.run_steps(1);
    h.input_mut().events.push(Event::PointerButton {
        pos: field.center(),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.input_mut().events.push(Event::PointerButton {
        pos: field.center(),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(2);
    h.input_mut().events.push(Event::Text(text.into()));
    h.run_steps(4);
}

#[test]
fn navigation_lists_goes_filters_and_closes() {
    let s = fixture();
    let sheet = s.active().unwrap().wb.active().unwrap();
    let table = sheet.tables[0].name.clone();
    let pivot = sheet.pivots[0].name.clone();
    let chart = format!("Chart {}", sheet.charts[0].id);
    let picture = format!("Picture {}", sheet.images[0].id);
    let shape = format!("{:?} {}", sheet.shapes[0].kind, sheet.shapes[0].id);
    let mut h = on_view(s);

    click(&mut h, "Navigation");
    assert_eq!(h.state().grid.pane.as_deref(), Some("navigation"));
    for label in ["Sheet1", "Other", &table, &pivot, &chart, &picture, &shape, "SalesName", "OtherTable", "OtherName"] {
        assert!(h.query_by_label(label).is_some(), "the Navigation pane lists {label:?}");
    }
    assert!(h.query_by_label("Secret").is_none(), "a hidden sheet is not listed");

    click(&mut h, "OtherTable");
    let d = h.state().session.active().unwrap();
    assert_eq!(d.wb.active().unwrap().name, "Other", "clicking an entry goes to its sheet");
    assert_eq!(d.selection.a1(), "A1:B3", "and selects the table's cells");

    type_search(&mut h, "OtherTable");
    assert!(h.query_by_label("OtherTable").is_some(), "the matching entry stays");
    assert!(h.query_by_label(&table).is_none(), "a non-matching table is filtered out");
    assert!(h.query_by_label(&pivot).is_none(), "a non-matching PivotTable is filtered out");

    click(&mut h, "Navigation");
    assert!(h.state().grid.pane.is_none(), "a second press closes the pane");
    assert!(h.query_by_label("OtherTable").is_none(), "the pane's rows are gone");
}

#[test]
fn navigation_goes_to_a_named_range() {
    let mut h = on_view(fixture());
    click(&mut h, "Navigation");
    click(&mut h, "SalesName");
    let d = h.state().session.active().unwrap();
    assert_eq!(d.selection.a1(), "A2:B3");
}
