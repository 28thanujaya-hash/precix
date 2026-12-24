//! A shape's own shadow (`a:spPr/a:effectLst/a:outerShdw`) is saved and read separately from its
//! text's shadow (`a:rPr/a:effectLst/a:outerShdw`).

use std::io::Read;
use std::sync::Arc;

use gridcraft_model::{Anchor, Color, Shape, ShapeFormat, ShapeKind, Sheet, Workbook};

use crate::{read_xlsx, write_xlsx};

fn drawing_xml(wb: &Workbook) -> String {
    let bytes = write_xlsx(wb).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut drawing = String::new();
    archive.by_name("xl/drawings/drawing1.xml").unwrap().read_to_string(&mut drawing).unwrap();
    drawing
}

#[test]
fn shape_and_text_shadows_round_trip_separately() {
    let mut sheet = Sheet::new("Sheet1");
    sheet.shapes.push(Shape {
        id: 1,
        kind: ShapeKind::Rectangle,
        anchor: Anchor { width: 120.0, height: 60.0, ..Default::default() },
        fill: Color::rgb(0x44, 0x72, 0xC4),
        line: Color::rgb(0x00, 0x00, 0x00),
        text: "Hi".into(),
        format: ShapeFormat { shadow: Some(Color::rgb(0x11, 0x22, 0x33)), text_shadow: Some(Color::rgb(0xAA, 0xBB, 0xCC)), ..Default::default() },
        rotation: 0.0,
        math: Default::default(),
    });
    let wb = Workbook { sheets: vec![Arc::new(sheet)], ..Default::default() };
    let xml = drawing_xml(&wb);
    assert_eq!(xml.matches("<a:effectLst><a:outerShdw").count(), 2, "one shadow on the shape and one on its text: {xml}");
    assert!(xml.contains(r#"<a:srgbClr val="112233"/>"#), "shape shadow colour: {xml}");
    assert!(xml.contains(r#"<a:srgbClr val="AABBCC"/>"#), "text shadow colour: {xml}");

    let (reopened, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    let shape = &reopened.sheet(0).unwrap().shapes[0];
    assert_eq!(shape.format.shadow, Some(Color::rgb(0x11, 0x22, 0x33)));
    assert_eq!(shape.format.text_shadow, Some(Color::rgb(0xAA, 0xBB, 0xCC)));
    assert_ne!(shape.format.shadow, shape.format.text_shadow);
}
