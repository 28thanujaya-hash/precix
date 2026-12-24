//! The six picture-format buttons on the Shape Format tab: each opens a menu, sets the selected
//! picture's format through `picture.format`, and undoes in one step.

use std::io::Cursor;

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::model::{Color, ImageFormat, ObjKind, ObjRef};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn png() -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(8, 6, image::Rgba([40, 120, 200, 255]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn session_with_picture() -> (Session, u32) {
    let mut s = crate::support::blank_session();
    let id = s.execute("insert.picture", json!({"base64": gridcraft_engine::io::base64_encode(&png()), "at": "C3"})).unwrap()["image"]
        .as_u64()
        .unwrap() as u32;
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
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn format(h: &Harness) -> ImageFormat {
    h.state().session.doc().unwrap().wb.active().unwrap().images[0].format.clone()
}

fn undo_steps(h: &Harness) -> usize {
    h.state().session.doc().unwrap().undo.len()
}

#[test]
fn picture_format_buttons_are_grey_without_a_picture() {
    let (mut s, _) = session_with_picture();
    let shape = s.execute("insert.shape", json!({"kind": "rectangle"})).unwrap()["shape"].as_u64().unwrap() as u32;
    let h = on_tab(s, Some(ObjRef::new(ObjKind::Shape, shape)));
    for label in ["Picture Border", "Picture Styles", "Picture Effects", "Corrections", "Transparency", "Artistic Effects"] {
        assert!(h.get_by_role_and_label(egui::accesskit::Role::Button, label).accesskit_node().is_disabled(), "{label}");
    }
}

#[test]
fn each_picture_format_button_sets_its_setting_and_undoes() {
    let cases: [(&str, &str, fn(&ImageFormat)); 6] = [
        ("Picture Border", "3 pt", |f| {
            assert_eq!(f.border_color, Some(Color::Rgb(0x000000)));
            assert_eq!(f.border_width_pt, 3.0);
        }),
        ("Picture Styles", "Thick Black Frame", |f| {
            assert_eq!(f.border_color, Some(Color::Rgb(0x000000)));
            assert!(f.border_width_pt > 0.75);
        }),
        ("Picture Effects", "Shadow On", |f| assert!(f.shadow)),
        ("Corrections", "Brightness +20%", |f| assert_eq!(f.brightness, 20)),
        ("Transparency", "50%", |f| assert_eq!(f.transparency, 50)),
        ("Artistic Effects", "Black and White Photo", |f| assert!(f.grayscale)),
    ];
    for (button, choice, check) in cases {
        let (s, id) = session_with_picture();
        let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Image, id)));
        let before = undo_steps(&h);
        click(&mut h, button);
        click(&mut h, choice);
        check(&format(&h));
        assert_eq!(undo_steps(&h), before + 1, "{button} makes one undo step");
        h.state_mut().run("edit.undo", json!({})).unwrap();
        h.run_steps(2);
        assert_eq!(format(&h), ImageFormat::default(), "{button} undoes");
    }
}
