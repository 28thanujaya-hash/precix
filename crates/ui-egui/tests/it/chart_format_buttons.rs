//! The eight chart-format buttons on the Format tab: each works on the selected chart and undoes
//! in one step.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, os::OperatingSystem, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::model::{ChartLook, Color, ObjKind, ObjRef};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn session_with_chart() -> (Session, u32) {
    let mut s = crate::support::blank_session();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Region", "Sales"], ["East", 10], ["West", 20]]})).unwrap();
    let id = s.execute("insert.chart", json!({"type": "column", "range": "A1:B3"})).unwrap()["chart"].as_u64().unwrap() as u32;
    (s, id)
}

fn on_tab(session: Session, selected: Option<ObjRef>) -> Harness {
    let mut app = crate::common::app(session);
    app.selected_object = selected;
    app.ui.ribbon_tab = "Format".into();
    let builder = crate::common::builder().with_os(OperatingSystem::Nix).with_size(vec2(6000.0, 800.0));
    let mut h = crate::common::harness_with(builder, app, 3);
    h.state_mut().ui.ribbon_tab = "Format".into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, "Format");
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

fn press(h: &mut Harness, key: Key, modifiers: Modifiers) {
    let ev = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    h.input_mut().events.extend([ev(true), ev(false)]);
    h.run_steps(2);
}

fn pick_custom_colour(h: &mut Harness, hex: &str) {
    click(h, "More Colors…");
    h.get_by_label("Hex").click();
    h.run_steps(2);
    press(h, Key::A, Modifiers::COMMAND);
    h.input_mut().events.push(Event::Text(hex.to_string()));
    h.run_steps(3);
    click(h, "  OK  ");
}

fn look(h: &Harness) -> ChartLook {
    h.state().session.doc().unwrap().wb.active().unwrap().charts[0].look.clone()
}

fn undo_steps(h: &Harness) -> usize {
    h.state().session.doc().unwrap().undo.len()
}

fn undo(h: &mut Harness) {
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
}

#[test]
fn each_chart_format_button_works_and_undoes() {
    let blank = ChartLook::default();

    // Alt Text opens the existing dialog for the chart.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Alt Text");
    let dialog = h.state_mut().dialog.as_mut().expect("the alt text dialog opens");
    assert_eq!(dialog.name(), "altText");
    dialog.values.insert("text".into(), json!("Sales by region"));
    h.run_steps(2);
    click(&mut h, "   OK   ");
    assert_eq!(look(&h).alt_text, "Sales by region");
    assert_eq!(undo_steps(&h), before + 1, "Alt Text makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);

    // Shape Outline width.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Shape Outline");
    click(&mut h, "3 pt");
    assert_eq!(look(&h).outline_width_pt, Some(3.0));
    assert_eq!(undo_steps(&h), before + 1, "Shape Outline makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);

    // Shape Effects.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Shape Effects");
    click(&mut h, "Blue Shadow");
    assert_eq!(look(&h).shadow_color, Some(Color::from_hex("#5B9BD5").unwrap()));
    assert_eq!(undo_steps(&h), before + 1, "Shape Effects makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);

    // Text Fill.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Text Fill");
    pick_custom_colour(&mut h, "#112233");
    assert_eq!(look(&h).text_color, Some(Color::from_hex("#112233").unwrap()));
    assert_eq!(undo_steps(&h), before + 1, "Text Fill makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);

    // Text Outline.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Text Outline");
    pick_custom_colour(&mut h, "#445566");
    assert_eq!(look(&h).text_outline_color, Some(Color::from_hex("#445566").unwrap()));
    assert_eq!(undo_steps(&h), before + 1, "Text Outline makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);

    // Text Effects.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Text Effects");
    click(&mut h, "Orange Shadow");
    assert_eq!(look(&h).text_shadow_color, Some(Color::from_hex("#ED7D31").unwrap()));
    assert_eq!(undo_steps(&h), before + 1, "Text Effects makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);

    // Text Styles.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Text Styles");
    click(&mut h, "Bold Blue");
    let styled = look(&h);
    assert_eq!(styled.text_color, Some(Color::from_hex("#5B9BD5").unwrap()));
    assert!(styled.text_bold);
    assert_eq!(undo_steps(&h), before + 1, "Text Styles makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);

    // Format Text Effects opens the Format Chart pane; use its text controls and undo.
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    let before = undo_steps(&h);
    click(&mut h, "Format Text Effects");
    assert_eq!(h.state().grid.pane.as_deref(), Some("formatChart"));
    h.run_steps(2);
    h.get_by_role_and_label(Role::DisclosureTriangle, "Text").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::CheckBox, "Text Shadow").click();
    h.run_steps(4);
    assert_eq!(look(&h).text_shadow_color, Some(Color::from_hex("#808080").unwrap()));
    assert_eq!(undo_steps(&h), before + 1, "Format Text Effects makes one undo step");
    undo(&mut h);
    assert_eq!(look(&h), blank);
}

#[test]
fn shape_outline_palette_sets_and_removes_the_colour() {
    let (s, id) = session_with_chart();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Chart, id)));
    click(&mut h, "Shape Outline");
    pick_custom_colour(&mut h, "#112233");
    assert_eq!(look(&h).outline_color, Some(Color::from_hex("#112233").unwrap()));
    undo(&mut h);
    click(&mut h, "Shape Outline");
    click(&mut h, "No Outline");
    assert_eq!(look(&h).outline_color, Some(Color::Auto), "none removes the outline");
}
