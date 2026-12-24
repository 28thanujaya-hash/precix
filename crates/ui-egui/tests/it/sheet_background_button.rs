//! Page Layout › Background...: opens the Insert Picture picker, shows a background set by the
//! command behind the cells, removes it on the next press, and undo brings it back.

use std::io::Cursor;

use egui::accesskit::Role;
use egui::{Shape, TextureId};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn png() -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(160, 120, image::Rgba([40, 120, 200, 255]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn on_page_layout(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Page Layout".into();
    let size = egui::vec2(6000.0, 800.0);
    let mut h = crate::common::harness_with(crate::common::builder().with_size(size), app, 3);
    h.state_mut().ui.ribbon_tab = "Page Layout".into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, "Page Layout");
    h
}

fn click(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn textured_tiles(h: &Harness) -> usize {
    fn scan(shape: &Shape) -> usize {
        match shape {
            Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => 1,
            Shape::Vec(shapes) => shapes.iter().map(scan).sum(),
            _ => 0,
        }
    }
    h.output().shapes.iter().map(|shape| scan(&shape.shape)).sum()
}

fn background(h: &Harness) -> Option<Vec<u8>> {
    h.state().session.doc().unwrap().wb.active().unwrap().background.as_deref().map(|d| d.to_vec())
}

#[test]
fn background_button_sets_removes_and_undoes() {
    let mut h = on_page_layout(crate::support::blank_session());
    click(&mut h, "Background...");
    let dialog = h.state().dialog.as_ref().expect("Background opens the picture picker");
    assert_eq!(dialog.name(), "insertPicture");
    assert_eq!(dialog.command, Some("pageLayout.background"));
    h.state_mut().dialog = None;
    h.run_steps(2);
    assert_eq!(textured_tiles(&h), 0);

    let data = png();
    h.state_mut().run("pageLayout.background", json!({"base64": gridcraft_engine::io::base64_encode(&data)})).unwrap();
    h.run_steps(3);
    assert_eq!(background(&h).as_deref(), Some(data.as_slice()), "the command stores the picture");
    assert!(textured_tiles(&h) >= 2, "the background is repeated behind the cells: {} tiles", textured_tiles(&h));

    let before = h.state().session.doc().unwrap().undo.len();
    click(&mut h, "Background...");
    assert_eq!(background(&h), None, "pressing the button again removes the background");
    assert_eq!(h.state().session.doc().unwrap().undo.len(), before + 1, "removal is one undo step");
    assert_eq!(textured_tiles(&h), 0, "no background tiles remain");

    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(3);
    assert_eq!(background(&h).as_deref(), Some(data.as_slice()), "undo brings the background back");
    assert!(textured_tiles(&h) >= 2, "and it shows on the grid again");
}
