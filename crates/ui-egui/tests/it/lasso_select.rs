//! Draw › Lasso Select selects the ink strokes inside a free loop; they move and delete together.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_engine::model::ShapeKind;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn draw_tab(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Draw".into();
    let mut h = crate::common::harness_with(crate::common::builder().with_step_dt(1.0 / 60.0).with_size(egui::vec2(6000.0, 800.0)), app, 3);
    h.state_mut().ui.ribbon_tab = "Draw".into();
    h.run_steps(3);
    h
}

fn sheet_to_screen(h: &Harness, x: f32, y: f32) -> Pos2 {
    let app = h.state();
    let sh = app.session.active().unwrap().wb.active().unwrap();
    let geo = app.grid.geo.as_ref().unwrap();
    let col = sh.col_at(x as f64);
    let row = sh.row_at(y as f64);
    geo.mirror_pos(pos2(geo.x(sh, col) + (x - sh.col_left(col) as f32) * geo.z, geo.y(sh, row) + (y - sh.row_top(row) as f32) * geo.z))
}

fn press_at(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

fn drag_path(h: &mut Harness, pts: &[Pos2]) {
    h.input_mut().events.extend([Event::PointerMoved(pts[0]), press_at(pts[0], true)]);
    h.step();
    for w in pts.windows(2) {
        for i in 1..=3 {
            let t = i as f32 / 3.0;
            h.input_mut().events.push(Event::PointerMoved(w[0] + (w[1] - w[0]) * t));
            h.step();
        }
    }
    h.input_mut().events.push(press_at(*pts.last().unwrap(), false));
    h.run_steps(3);
}

fn key(h: &mut Harness, key: Key) {
    h.input_mut().events.push(Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.input_mut().events.push(Event::Key { key, physical_key: Some(key), pressed: false, repeat: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
}

fn abs_pos(sh: &gridcraft_engine::model::Sheet, id: u32) -> (f32, f32) {
    let sp = sh.shapes.iter().find(|s| s.id == id).unwrap();
    (sh.col_left(sp.anchor.cell.col) as f32 + sp.anchor.dx, sh.row_top(sp.anchor.cell.row) as f32 + sp.anchor.dy)
}

fn three_strokes() -> (Session, [u32; 3]) {
    let mut s = crate::support::blank_session();
    let a = s.execute("draw.stroke", json!({"points": [[80, 60], [95, 90], [110, 60]]})).unwrap()["shape"].as_u64().unwrap() as u32;
    let b = s.execute("draw.stroke", json!({"points": [[140, 65], [155, 95], [170, 65]]})).unwrap()["shape"].as_u64().unwrap() as u32;
    let c = s.execute("draw.stroke", json!({"points": [[420, 220], [435, 250], [450, 220]]})).unwrap()["shape"].as_u64().unwrap() as u32;
    (s, [a, b, c])
}

fn lasso_first_two(h: &mut Harness) {
    let corners = [(60.0, 45.0), (200.0, 45.0), (200.0, 115.0), (60.0, 115.0), (60.0, 45.0)];
    let pts: Vec<Pos2> = corners.iter().map(|&(x, y)| sheet_to_screen(h, x, y)).collect();
    drag_path(h, &pts);
}

#[test]
fn lasso_select_button_selects_inside_strokes_and_esc_turns_it_off() {
    let (s, [a, b, c]) = three_strokes();
    let mut h = draw_tab(s);
    h.get_by_role_and_label(Role::Button, "Lasso Select").click();
    h.run_steps(3);
    assert_eq!(h.state().session.draw_tool, "lasso");
    lasso_first_two(&mut h);
    let selected = h.state().selected_ink_ids();
    assert_eq!(selected, vec![a, b], "the two strokes inside the loop are selected");
    assert!(!selected.contains(&c));
    key(&mut h, Key::Escape);
    assert!(h.state().session.draw_tool.is_empty(), "Esc turns the lasso off");
}

#[test]
fn deleting_lasso_selected_strokes_is_one_undo_step() {
    let (s, [a, b, c]) = three_strokes();
    let mut h = draw_tab(s);
    h.get_by_role_and_label(Role::Button, "Lasso Select").click();
    h.run_steps(3);
    lasso_first_two(&mut h);
    assert_eq!(h.state().selected_ink_ids(), vec![a, b]);
    let undo_before = h.state().session.active().unwrap().undo.len();
    key(&mut h, Key::Delete);
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    assert_eq!(sh.shapes.iter().map(|s| s.id).collect::<Vec<_>>(), vec![c], "both selected strokes are deleted");
    assert_eq!(h.state().session.active().unwrap().undo.len(), undo_before + 1, "one undo step");
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    assert_eq!(sh.shapes.iter().filter(|s| s.kind == ShapeKind::Ink).count(), 3, "one undo restores both strokes");
}

#[test]
fn dragging_selected_strokes_moves_them_together_in_one_undo_step() {
    let (s, [a, b, c]) = three_strokes();
    let mut h = draw_tab(s);
    h.get_by_role_and_label(Role::Button, "Lasso Select").click();
    h.run_steps(3);
    lasso_first_two(&mut h);
    let before = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        [abs_pos(sh, a), abs_pos(sh, b), abs_pos(sh, c)]
    };
    let start = sheet_to_screen(&h, 90.0, 70.0);
    let end = start + egui::vec2(70.0, 20.0);
    drag_path(&mut h, &[start, end]);
    let after = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        [abs_pos(sh, a), abs_pos(sh, b), abs_pos(sh, c)]
    };
    let dx = (after[0].0 - before[0].0, after[1].0 - before[1].0);
    assert!(dx.0 > 1.0, "the dragged strokes moved: {before:?} -> {after:?}");
    assert!((dx.0 - dx.1).abs() < 0.1, "both strokes moved by the same amount: {dx:?}");
    assert_eq!(after[2], before[2], "the unselected stroke stayed");
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    let restored = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        [abs_pos(sh, a), abs_pos(sh, b)]
    };
    assert_eq!(restored, [before[0], before[1]], "one undo restores both strokes");
}

#[test]
fn moving_lasso_selected_strokes_to_the_edge_keeps_their_spacing() {
    let mut s = crate::support::blank_session();
    let a = s.execute("draw.stroke", json!({"points": [[2, 60], [12, 90], [22, 60]]})).unwrap()["shape"].as_u64().unwrap() as u32;
    let b = s.execute("draw.stroke", json!({"points": [[32, 65], [47, 95], [62, 65]]})).unwrap()["shape"].as_u64().unwrap() as u32;
    let mut h = draw_tab(s);
    h.get_by_role_and_label(Role::Button, "Lasso Select").click();
    h.run_steps(3);
    let corners = [(1.0, 45.0), (80.0, 45.0), (80.0, 110.0), (1.0, 110.0), (1.0, 45.0)];
    let pts: Vec<Pos2> = corners.iter().map(|&(x, y)| sheet_to_screen(&h, x, y)).collect();
    drag_path(&mut h, &pts);
    assert_eq!(h.state().selected_ink_ids(), vec![a, b]);
    let before = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        [abs_pos(sh, a), abs_pos(sh, b)]
    };
    key(&mut h, Key::ArrowLeft);
    let after_key = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        [abs_pos(sh, a), abs_pos(sh, b)]
    };
    assert!(after_key[0].0.abs() < 0.01, "the leftmost stroke stops at the edge");
    assert!(
        ((after_key[1].0 - after_key[0].0) - (before[1].0 - before[0].0)).abs() < 0.01,
        "the common movement is limited once, keeping their spacing: {after_key:?}"
    );
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    let start = sheet_to_screen(&h, 10.0, 70.0);
    let end = start + egui::vec2(-200.0, 0.0);
    drag_path(&mut h, &[start, end]);
    let after_drag = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        [abs_pos(sh, a), abs_pos(sh, b)]
    };
    assert!(after_drag[0].0.abs() < 0.01, "dragging to the edge stops the group there");
    assert!(
        ((after_drag[1].0 - after_drag[0].0) - (before[1].0 - before[0].0)).abs() < 0.01,
        "dragging limits the movement once for the group: {after_drag:?}"
    );
}
