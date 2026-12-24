//! Compress Pictures on the Shape Format tab: grey without a picture, opens its window, shrinks
//! the stored pixels for the chosen resolution (one picture or all), keeps transparency and the
//! picture's sheet size, reports the saved bytes, and undoes in one step.

use std::io::Cursor;

use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::model::{ObjKind, ObjRef};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn png(w: u32, h: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_fn(w, h, |x, y| {
        let alpha = if (x / 16 + y / 16) % 2 == 0 { 128 } else { 255 };
        image::Rgba([(x % 251) as u8, (y % 241) as u8, ((x * 3 + y * 5) % 256) as u8, alpha])
    });
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn session_with_pictures(count: usize) -> (Session, Vec<u32>) {
    let mut s = crate::support::blank_session();
    let b64 = gridcraft_engine::io::base64_encode(&png(800, 600));
    let mut ids = Vec::new();
    for i in 0..count {
        let id = s.execute("insert.picture", json!({"base64": b64, "at": format!("C{}", 3 + i * 6), "width": 320, "height": 240})).unwrap()["image"]
            .as_u64()
            .unwrap() as u32;
        ids.push(id);
    }
    (s, ids)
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

fn click(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn image(h: &Harness, id: u32) -> gridcraft_engine::model::Image {
    h.state().session.doc().unwrap().wb.active().unwrap().images.iter().find(|i| i.id == id).unwrap().clone()
}

fn undo_steps(h: &Harness) -> usize {
    h.state().session.doc().unwrap().undo.len()
}

fn choose(h: &mut Harness, ppi: &str) {
    h.get_by_role_and_label(Role::RadioButton, ppi).click();
    h.run_steps(3);
    click(h, "   OK   ");
}

#[test]
fn compress_pictures_is_grey_without_a_selected_picture() {
    let mut s = crate::support::blank_session();
    let shape = s.execute("insert.shape", json!({"kind": "rectangle"})).unwrap()["shape"].as_u64().unwrap() as u32;
    let h = on_tab(s, Some(ObjRef::new(ObjKind::Shape, shape)));
    assert!(h.get_by_role_and_label(Role::Button, "Compress Pictures").accesskit_node().is_disabled());
}

#[test]
fn compress_pictures_shrinks_the_chosen_pictures_and_undoes_once() {
    let (s, ids) = session_with_pictures(2);
    let originals: Vec<Vec<u8>> =
        ids.iter().map(|&id| s.doc().unwrap().wb.active().unwrap().images.iter().find(|i| i.id == id).unwrap().data.to_vec()).collect();
    let mut h = on_tab(s, Some(ObjRef::new(ObjKind::Image, ids[0])));

    let before = undo_steps(&h);
    click(&mut h, "Compress Pictures");
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("compressPictures"));
    assert_eq!(h.get_by_role_and_label(Role::CheckBox, "Apply only to this picture").accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(h.get_by_role_and_label(Role::RadioButton, "220 pixels per inch").accesskit_node().toggled(), Some(Toggled::True));
    for label in ["330 pixels per inch", "220 pixels per inch", "150 pixels per inch", "96 pixels per inch"] {
        assert!(h.query_by_role_and_label(Role::RadioButton, label).is_some(), "{label}");
    }
    choose(&mut h, "96 pixels per inch");
    assert!(h.state().message.is_none(), "{:?}", h.state().message);

    let first = image(&h, ids[0]);
    let second = image(&h, ids[1]);
    assert!(first.data.len() < originals[0].len(), "the selected picture got smaller");
    assert_eq!(second.data.to_vec(), originals[1], "the other picture is untouched");
    assert_eq!((first.anchor.width, first.anchor.height), (320.0, 240.0), "the picture keeps its size on the sheet");
    assert_eq!(first.mime, "image/png", "PNG stays PNG");
    let decoded = image::load_from_memory(&first.data).unwrap().to_rgba8();
    assert_eq!((decoded.width(), decoded.height()), (320, 240));
    assert!(decoded.pixels().any(|p| p[3] < 255), "transparency is kept");
    assert_eq!(undo_steps(&h), before + 1, "one undo step");
    assert!(h.state().toast.as_ref().is_some_and(|(text, _)| text.contains("smaller")), "says how much smaller");
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(image(&h, ids[0]).data.to_vec(), originals[0], "undo restores the old bytes");

    // With "Apply only to this picture" off, every picture on the sheet is compressed.
    let before = undo_steps(&h);
    click(&mut h, "Compress Pictures");
    h.get_by_role_and_label(Role::CheckBox, "Apply only to this picture").click();
    h.run_steps(3);
    choose(&mut h, "96 pixels per inch");
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
    for (i, id) in ids.iter().enumerate() {
        assert!(image(&h, *id).data.len() < originals[i].len(), "picture {id} got smaller");
        assert_eq!((image(&h, *id).anchor.width, image(&h, *id).anchor.height), (320.0, 240.0));
    }
    assert_eq!(undo_steps(&h), before + 1, "all pictures in one undo step");
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    for (i, id) in ids.iter().enumerate() {
        assert_eq!(image(&h, *id).data.to_vec(), originals[i], "undo restores every old picture");
    }
}

#[test]
fn compress_pictures_keeps_stretched_pictures_sharp_and_small_jpegs_untouched() {
    let mut s = crate::support::blank_session();
    let stretched = gridcraft_engine::io::base64_encode(&png(800, 600));
    s.execute("insert.picture", json!({"base64": stretched, "at": "C3", "width": 80, "height": 300})).unwrap();
    let mut jpeg = Cursor::new(Vec::new());
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 100);
    image::load_from_memory(&png(200, 100)).unwrap().to_rgb8().write_with_encoder(encoder).unwrap();
    let jpeg = jpeg.into_inner();
    s.execute("insert.picture", json!({"base64": gridcraft_engine::io::base64_encode(&jpeg), "at": "C30", "width": 200, "height": 100})).unwrap();

    s.execute("picture.compress", json!({"ppi": 96})).unwrap();

    let images = &s.doc().unwrap().wb.active().unwrap().images;
    let first = image::load_from_memory(&images[0].data).unwrap();
    assert_eq!((first.width(), first.height()), (400, 300), "enough pixels for the stretched height");
    assert_eq!(images[1].data.to_vec(), jpeg, "a JPEG that is small enough is not written again");
}
