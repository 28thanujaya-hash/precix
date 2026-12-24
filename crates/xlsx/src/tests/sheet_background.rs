//! A sheet's background picture round-trips as Excel's worksheet `<picture>` and image part,
//! sharing its media with ordinary pictures.

use std::io::Read;
use std::sync::Arc;

use gridcraft_core::CellRef;
use gridcraft_model::{Anchor, Image, Sheet, Workbook};

use crate::{read_xlsx, write_xlsx};

fn png(fill: u8) -> Vec<u8> {
    let mut v = b"\x89PNG\r\n\x1a\n".to_vec();
    v.extend(std::iter::repeat_n(fill, 4096));
    v
}

fn names(bytes: &[u8]) -> Vec<String> {
    let z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    z.file_names().map(|n| n.unwrap().into_owned()).collect()
}

fn text(bytes: &[u8], name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

#[test]
fn sheet_background_round_trips_and_shares_its_media() {
    let data = png(3);
    let mut background = Sheet::new("Background");
    background.background = Some(data.clone().into());
    let mut pictures = Sheet::new("Pictures");
    pictures.images.push(Image {
        id: 1,
        anchor: Anchor { cell: CellRef::parse("B2").unwrap(), width: 40.0, height: 30.0, ..Default::default() },
        data: data.clone().into(),
        mime: "image/png".into(),
        alt: String::new(),
        format: Default::default(),
    });
    let wb = Workbook { sheets: vec![Arc::new(background), Arc::new(pictures)], ..Default::default() };
    let bytes = write_xlsx(&wb).unwrap();

    let sheet_xml = text(&bytes, "xl/worksheets/sheet1.xml");
    assert!(sheet_xml.contains("<picture r:id=\""), "worksheet has Excel's background picture element: {sheet_xml}");
    let rels = text(&bytes, "xl/worksheets/_rels/sheet1.xml.rels");
    assert!(rels.contains("/relationships/image\""), "background picture relationship: {rels}");
    assert!(rels.contains("../media/"), "background picture points to a media part: {rels}");
    assert_eq!(
        names(&bytes).iter().filter(|n| n.starts_with("xl/media/")).count(),
        1,
        "the background and the floating picture share one media part"
    );

    let back = read_xlsx(&bytes).unwrap().0;
    assert_eq!(back.sheets[0].background.as_deref().map(Vec::as_slice), Some(data.as_slice()));
    assert_eq!(back.sheets[1].images[0].data.as_slice(), data.as_slice());
    // A second save of what was read back keeps the background and still only one media part.
    let again = write_xlsx(&back).unwrap();
    assert_eq!(names(&again).iter().filter(|n| n.starts_with("xl/media/")).count(), 1);
    let reopened = read_xlsx(&again).unwrap().0;
    assert_eq!(reopened.sheets[0].background.as_deref().map(Vec::as_slice), Some(data.as_slice()));
}
