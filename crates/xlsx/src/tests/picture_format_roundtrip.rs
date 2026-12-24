//! A picture's formatting (border, shadow, rounded corners, corrections, transparency, grayscale)
//! is saved in DrawingML `spPr`/`blip` and read back, while its bytes stay untouched.

use std::io::Read;
use std::sync::Arc;

use gridcraft_core::CellRef;
use gridcraft_model::{Anchor, Color, Image, ImageFormat, Sheet, Workbook};

use crate::xml::El;
use crate::{read_xlsx, write_xlsx};

fn find<'a>(el: &'a El, name: &str) -> Option<&'a El> {
    if el.name == name {
        return Some(el);
    }
    el.children.iter().find_map(|child| find(child, name))
}

#[test]
fn a_picture_with_every_format_setting_round_trips() {
    let data = b"\x89PNG\r\n\x1a\nformat-test".to_vec();
    let format = ImageFormat {
        border_color: Some(Color::Rgb(0x112233)),
        border_width_pt: 3.0,
        shadow: true,
        rounded_corners: true,
        brightness: 20,
        contrast: -20,
        transparency: 30,
        grayscale: true,
    };
    let mut sheet = Sheet::new("Pictures");
    sheet.images.push(Image {
        id: 1,
        anchor: Anchor { cell: CellRef::parse("B2").unwrap(), width: 120.0, height: 80.0, ..Default::default() },
        data: data.clone().into(),
        mime: "image/png".into(),
        alt: "Logo".into(),
        format: format.clone(),
    });
    let wb = Workbook { sheets: vec![Arc::new(sheet)], ..Default::default() };
    let bytes = write_xlsx(&wb).unwrap();

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.clone())).unwrap();
    let mut drawing = String::new();
    archive.by_name("xl/drawings/drawing1.xml").unwrap().read_to_string(&mut drawing).unwrap();
    let root = crate::xml::parse(drawing.as_bytes()).unwrap();
    let pic = find(&root, "pic").unwrap();
    let sp_pr = pic.child("spPr").unwrap();
    assert_eq!(sp_pr.child("prstGeom").and_then(|g| g.attr("prst")), Some("roundRect"));
    let line = sp_pr.child("ln").unwrap();
    assert_eq!(line.attr_i64("w"), Some(3 * 12700));
    assert_eq!(line.path(&["solidFill", "srgbClr"]).and_then(|c| c.attr("val")), Some("112233"));
    assert!(sp_pr.path(&["effectLst", "outerShdw"]).is_some());
    let blip = pic.path(&["blipFill", "blip"]).unwrap();
    let lum = blip.child("lum").unwrap();
    assert_eq!((lum.attr_i64("bright"), lum.attr_i64("contrast")), (Some(20000), Some(-20000)));
    assert_eq!(blip.child("alphaModFix").and_then(|a| a.attr_i64("amt")), Some(70000));
    assert!(blip.child("grayscl").is_some());

    let (reopened, _) = read_xlsx(&bytes).unwrap();
    let picture = &reopened.sheet(0).unwrap().images[0];
    assert_eq!(picture.format, format);
    assert_eq!(picture.data.as_ref(), &data, "the picture bytes are unchanged");
}
