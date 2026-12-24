//! The Slicer tab's Slicer Styles menu: picks a built-in style from the ribbon, paints the
//! slicer in the workbook theme's accent colour, and undoes in one step.

use egui::accesskit::Role;
use egui::{Color32, Shape};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::model::{ObjKind, ObjRef, slicer_style_colors};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn session_with_slicer() -> (Session, u32) {
    let mut s = crate::support::blank_session();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Region", "Sales"], ["East", 10], ["West", 20], ["North", 30]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B4", "name": "Sales"})).unwrap();
    let id = s.execute("table.insertSlicer", json!({"column": "Region", "at": "D2"})).unwrap()["slicer"].as_u64().unwrap() as u32;
    // One value selected leaves both selected and unselected tiles on screen.
    s.execute("slicer.toggle", json!({"slicer": id, "value": "East"})).unwrap();
    (s, id)
}

fn on_tab(session: Session, selected: Option<ObjRef>) -> Harness {
    let mut app = crate::common::app(session);
    app.selected_object = selected;
    app.ui.ribbon_tab = "Slicer".into();
    let size = egui::vec2(6000.0, 800.0);
    let mut h = crate::common::harness_with(crate::common::builder().with_size(size), app, 3);
    h.state_mut().ui.ribbon_tab = "Slicer".into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, "Slicer");
    h
}

/// Clicks the topmost button `label` (the popup may paint over the ribbon).
fn click(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn shape_has(h: &Harness, check: &dyn Fn(&Shape) -> bool) -> bool {
    fn scan(shape: &Shape, check: &dyn Fn(&Shape) -> bool) -> bool {
        match shape {
            Shape::Vec(shapes) => shapes.iter().any(|shape| scan(shape, check)),
            _ => check(shape),
        }
    }
    h.output().shapes.iter().any(|shape| scan(&shape.shape, check))
}

fn painted_fill(h: &Harness, rgb: [u8; 3]) -> bool {
    let color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    shape_has(h, &|shape| matches!(shape, Shape::Rect(rect) if rect.fill == color))
}

fn painted_border(h: &Harness, rgb: [u8; 3]) -> bool {
    let color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    shape_has(h, &|shape| matches!(shape, Shape::Rect(rect) if rect.stroke.color == color && rect.stroke.width > 0.0))
}

fn style_of(h: &Harness) -> String {
    h.state().session.doc().unwrap().wb.active().unwrap().slicers[0].style.clone()
}

fn undo_steps(h: &Harness) -> usize {
    h.state().session.doc().unwrap().undo.len()
}

#[test]
fn slicer_styles_button_sets_the_style_and_colours_and_undoes() {
    let (s, id) = session_with_slicer();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Slicer, id)));
    let theme = h.state().session.doc().unwrap().wb.theme.clone();
    let before = undo_steps(&h);
    let default = slicer_style_colors("", &theme);
    assert!(painted_fill(&h, default.header_bg), "default header uses accent 1");

    click(&mut h, "Slicer Styles");
    click(&mut h, "Light Orange");
    assert_eq!(style_of(&h), "SlicerStyleLight2");
    assert_eq!(undo_steps(&h), before + 1, "choosing a style is one undo step");
    let colors = slicer_style_colors("SlicerStyleLight2", &theme);
    assert_eq!(colors.selected_bg, [0xE9, 0x71, 0x32], "Light Orange follows accent 2");
    assert!(painted_fill(&h, colors.header_bg), "header");
    assert!(painted_fill(&h, colors.selected_bg), "selected tile");
    assert!(painted_fill(&h, colors.unselected_bg), "unselected tile");
    assert!(painted_border(&h, colors.border), "border");

    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(style_of(&h), "");
    assert!(painted_fill(&h, default.header_bg), "undo restores the default look");
}
