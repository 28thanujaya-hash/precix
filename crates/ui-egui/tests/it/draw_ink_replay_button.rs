//! Draw › Ink Replay plays the sheet's ink back as a picture, without editing the workbook.

use egui::accesskit::Role;
use egui::epaint::ColorMode;
use egui::{Color32, Shape};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

const RED: Color32 = Color32::from_rgb(0xAA, 0x11, 0x22);
const BLUE: Color32 = Color32::from_rgb(0x22, 0x33, 0xAA);

fn draw_tab(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Draw".into();
    // Wide enough for the whole tab, so the button is on the card.
    let mut h = crate::common::harness_with(crate::common::builder().with_step_dt(1.0 / 30.0).with_size(egui::vec2(6000.0, 800.0)), app, 3);
    h.state_mut().ui.ribbon_tab = "Draw".into();
    h.run_steps(3);
    h
}

/// The points of every painted ink path in `color`.
fn painted_ink(h: &Harness, color: Color32) -> Vec<Vec<egui::Pos2>> {
    h.output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Path(p) if matches!(p.stroke.color, ColorMode::Solid(c) if c == color) => Some(p.points.clone()),
            _ => None,
        })
        .collect()
}

fn ink_point_count(h: &Harness) -> usize {
    painted_ink(h, RED).iter().chain(painted_ink(h, BLUE).iter()).map(Vec::len).sum()
}

#[test]
fn draw_ink_replay_plays_ink_back_without_editing_and_is_grey_on_a_blank_sheet() {
    let mut s = crate::support::blank_session();
    let first = [[50.0, 50.0], [80.0, 60.0], [120.0, 55.0], [160.0, 80.0], [200.0, 50.0]];
    let second = [[50.0, 130.0], [80.0, 150.0], [120.0, 140.0], [160.0, 160.0], [200.0, 130.0]];
    s.execute("draw.stroke", json!({"points": first, "color": "#AA1122", "width": 2.0})).unwrap();
    s.execute("draw.stroke", json!({"points": second, "color": "#2233AA", "width": 2.0})).unwrap();
    let before_wb = s.active().unwrap().wb.clone();
    let before_revision = s.active().unwrap().revision;
    let before_undo = s.active().unwrap().undo.len();
    let before_journal = s.journal.len();
    let before_dirty = s.active().unwrap().is_dirty();

    let mut h = draw_tab(s);
    let total = first.len() + second.len();
    assert_eq!(ink_point_count(&h), total, "all ink is shown before the replay");

    h.get_by_role_and_label(Role::Button, "Ink Replay").click();
    let mut early = 0;
    for _ in 0..5 {
        h.run_steps(1);
        early = ink_point_count(&h);
        if early > 0 {
            break;
        }
    }
    assert!(early > 0 && early < total, "the replay starts with only part of the ink drawn, got {early} of {total}");

    for _ in 0..100 {
        if ink_point_count(&h) == total {
            break;
        }
        h.run_steps(1);
    }
    assert_eq!(ink_point_count(&h), total, "the replay ends by itself with all ink drawn");
    assert_eq!(painted_ink(&h, RED).iter().map(Vec::len).sum::<usize>(), first.len());
    assert_eq!(painted_ink(&h, BLUE).iter().map(Vec::len).sum::<usize>(), second.len());

    let d = h.state().session.active().unwrap();
    assert!(std::sync::Arc::ptr_eq(&d.wb, &before_wb), "the workbook did not change");
    assert_eq!(d.revision, before_revision, "no new revision");
    assert_eq!(d.undo.len(), before_undo, "no new undo step");
    assert_eq!(d.is_dirty(), before_dirty, "no new unsaved change");
    assert_eq!(h.state().session.journal.len(), before_journal, "no command ran");

    let blank = draw_tab(crate::support::blank_session());
    assert!(blank.get_by_role_and_label(Role::Button, "Ink Replay").accesskit_node().is_disabled(), "a sheet without ink leaves the button grey");
}
