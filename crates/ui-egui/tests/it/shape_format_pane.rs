//! Shape Effects, Format Object and Format Text Effects on the Shape Format tab: each button works
//! on the selected shape, opens the Format Shape pane where needed, changes it and undoes once.

use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::model::{Color, ObjKind, ObjRef, ShapeKind};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn session_with_shape(kind: &str) -> (Session, u32) {
    let mut s = crate::support::blank_session();
    let id = s.execute("insert.shape", json!({"kind": kind, "text": "Hi"})).unwrap()["shape"].as_u64().unwrap() as u32;
    (s, id)
}

fn on_tab(session: Session, selected: Option<ObjRef>) -> Harness {
    let mut app = crate::common::app(session);
    app.selected_object = selected;
    app.ui.ribbon_tab = "Shape Format".into();
    let size = egui::vec2(6000.0, 800.0);
    let mut h = crate::common::harness_with(crate::common::builder().with_size(size), app, 3);
    h.state_mut().ui.ribbon_tab = "Shape Format".into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, "Shape Format");
    h
}

/// Clicks the topmost button `label` (a popup may paint over the ribbon).
fn click(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn checkbox(h: &mut Harness, label: &str) {
    h.get_by_role_and_label(Role::CheckBox, label).click();
    h.run_steps(4);
}

fn shape(h: &Harness, id: u32) -> gridcraft_engine::model::Shape {
    h.state().session.doc().unwrap().wb.active().unwrap().shapes.iter().find(|s| s.id == id).unwrap().clone()
}

fn undo_steps(h: &Harness) -> usize {
    h.state().session.doc().unwrap().undo.len()
}

fn undo(h: &mut Harness) {
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
}

fn selected(id: u32) -> Option<ObjRef> {
    Some(ObjRef::new(ObjKind::Shape, id))
}

#[test]
fn shape_format_buttons_are_grey_without_a_usable_shape() {
    let h = on_tab(crate::support::blank_session(), None);
    for label in ["Shape Effects", "Format Object", "Format Text Effects"] {
        assert!(h.get_by_role_and_label(Role::Button, label).accesskit_node().is_disabled(), "{label} without a selection");
    }
    let (s, line) = session_with_shape("line");
    let h = on_tab(s, selected(line));
    assert!(!h.get_by_role_and_label(Role::Button, "Shape Effects").accesskit_node().is_disabled());
    assert!(!h.get_by_role_and_label(Role::Button, "Format Object").accesskit_node().is_disabled());
    assert!(h.get_by_role_and_label(Role::Button, "Format Text Effects").accesskit_node().is_disabled(), "a line cannot hold text");

    let mut app = crate::common::app(crate::support::blank_session());
    app.grid.pane = Some("formatShape".into());
    let h = crate::common::harness_with(crate::common::builder().with_size(vec2(1200.0, 800.0)), app, 3);
    assert!(h.query_by_label("Select a shape to format it.").is_some(), "the pane tells the user to select a shape");
}

#[test]
fn shape_effects_menu_sets_the_shadows_and_undoes() {
    let (s, id) = session_with_shape("rectangle");
    let mut h = on_tab(s, selected(id));
    let before = undo_steps(&h);
    click(&mut h, "Shape Effects");
    click(&mut h, "Blue Shadow");
    assert_eq!(shape(&h, id).format.shadow, Some(Color::from_hex("#5B9BD5").unwrap()));
    assert_eq!(undo_steps(&h), before + 1);
    undo(&mut h);
    assert_eq!(shape(&h, id).format.shadow, None);

    click(&mut h, "Shape Effects");
    click(&mut h, "Gray Shadow");
    assert_eq!(shape(&h, id).format.shadow, Some(Color::from_hex("#808080").unwrap()));
    click(&mut h, "Shape Effects");
    click(&mut h, "No Shadow");
    assert_eq!(shape(&h, id).format.shadow, None);
}

#[test]
fn format_object_opens_the_format_shape_pane_and_undoes() {
    let (s, id) = session_with_shape("rectangle");
    let mut h = on_tab(s, selected(id));
    let before = undo_steps(&h);
    click(&mut h, "Format Object");
    assert_eq!(h.state().grid.pane.as_deref(), Some("formatShape"));
    h.run_steps(2);
    checkbox(&mut h, "Shadow");
    assert_eq!(shape(&h, id).format.shadow, Some(Color::from_hex("#808080").unwrap()));
    assert_eq!(undo_steps(&h), before + 1);
    undo(&mut h);
    assert_eq!(shape(&h, id).format.shadow, None);
}

#[test]
fn format_text_effects_opens_the_pane_text_part_and_undoes() {
    let (s, id) = session_with_shape("rectangle");
    let mut h = on_tab(s, selected(id));
    let before = undo_steps(&h);
    click(&mut h, "Format Text Effects");
    assert_eq!(h.state().grid.pane.as_deref(), Some("formatShape"));
    h.run_steps(2);
    assert!(
        h.get_by_label("Text").rect().top() < h.get_by_label("Shape").rect().top(),
        "Format Text Effects shows the Text part above the Shape part"
    );
    checkbox(&mut h, "Text Shadow");
    let sh = shape(&h, id);
    assert_eq!(sh.format.text_shadow, Some(Color::from_hex("#808080").unwrap()));
    assert_eq!(sh.format.shadow, None, "the text shadow is separate from the shape's own");
    assert_eq!(undo_steps(&h), before + 1);
    undo(&mut h);
    assert_eq!(shape(&h, id).format.text_shadow, None);

    let before = undo_steps(&h);
    checkbox(&mut h, "Bold");
    assert!(shape(&h, id).format.bold);
    assert_eq!(undo_steps(&h), before + 1);
    undo(&mut h);
    assert!(!shape(&h, id).format.bold);
}

#[test]
fn dragging_a_pane_slider_makes_one_undo_step() {
    let (s, id) = session_with_shape("rectangle");
    let mut h = on_tab(s, selected(id));
    click(&mut h, "Format Object");
    h.run_steps(2);
    let before = undo_steps(&h);
    let r = h.get_all_by_role(Role::Slider).next().expect("the outline width slider").rect();
    let start = r.left_center() + vec2(20.0, 0.0);
    let end = start + vec2(60.0, 0.0);
    h.input_mut().events.push(Event::PointerMoved(start));
    h.run_steps(1);
    h.input_mut().events.push(Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.run_steps(1);
    for step in 1..=6 {
        h.input_mut().events.push(Event::PointerMoved(start + vec2(10.0 * step as f32, 0.0)));
        h.run_steps(1);
    }
    h.input_mut().events.push(Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
    assert_eq!(undo_steps(&h), before + 1, "the whole drag is one undo step");
    assert!(shape(&h, id).format.line_width_pt.is_some());
}
