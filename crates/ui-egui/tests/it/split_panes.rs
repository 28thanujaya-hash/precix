//! View › Split divides the grid into panes sharing row and column scroll positions.

use egui::epaint::ColorMode;
use egui::{Color32, Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Shape, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::{ObjKind, ObjRef};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn on_view(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "View".into();
    let mut h = crate::common::harness_with(crate::common::builder().with_size(vec2(6000.0, 800.0)), app, 3);
    h.state_mut().ui.ribbon_tab = "View".into();
    h.run_steps(3);
    h
}

fn press_split(h: &mut Harness) {
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, "Split")
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .expect("View tab has Split")
        .click();
    h.run_steps(4);
}

fn drag(h: &mut Harness, from: Pos2, to: Pos2) {
    let press = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    h.input_mut().events.extend([Event::PointerMoved(from), press(from, true)]);
    h.step();
    for i in 1..=6 {
        let t = i as f32 / 6.0;
        h.input_mut().events.push(Event::PointerMoved(from + (to - from) * t));
        h.step();
    }
    h.input_mut().events.push(press(to, false));
    h.run_steps(3);
}

fn click(h: &mut Harness, at: Pos2) {
    let press = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    h.input_mut().events.extend([Event::PointerMoved(at), press(true)]);
    h.step();
    h.input_mut().events.push(press(false));
    h.run_steps(3);
}

#[test]
fn the_split_button_divides_the_view_and_toggles_off() {
    let mut session = crate::support::blank_session();
    session.execute("selection.set", json!({"cell": "B3"})).unwrap();
    let mut h = on_view(session);
    press_split(&mut h);
    {
        let app = h.state();
        let sh = app.session.active().unwrap().wb.active().unwrap();
        let split = sh.split_pane.as_ref().expect("Split makes a split pane");
        assert!(sh.freeze.is_none());
        assert!(split.x.is_some_and(|x| x > 0.0) && split.y.is_some_and(|y| y > 0.0));
        let geo = app.grid.geo.as_ref().expect("the grid was laid out");
        assert_eq!(geo.split_panes().len(), 4);
        let (_, _, first) = geo.split_panes()[0];
        assert!(first.width() > 0.0 && first.height() > 0.0);
        assert_eq!(app.session.active().unwrap().undo.len(), 1, "split is one undo step");
    }
    press_split(&mut h);
    let app = h.state();
    let sh = app.session.active().unwrap().wb.active().unwrap();
    assert!(sh.split_pane.is_none(), "a second press removes the split");
    assert!(app.grid.geo.as_ref().is_some_and(|g| g.split.is_none()));
}

#[test]
fn split_with_a1_divides_the_view_in_the_middle() {
    let mut h = on_view(crate::support::blank_session());
    press_split(&mut h);
    let geo = h.state().grid.geo.as_ref().unwrap();
    let panes = geo.split_panes();
    assert_eq!(panes.len(), 4);
    assert!((geo.split_x().unwrap() - geo.cells.center().x).abs() < 2.0);
    assert!((geo.split_y().unwrap() - geo.cells.center().y).abs() < 2.0);
}

#[test]
fn the_wheel_scrolls_shared_pane_rows_and_columns() {
    let mut h = on_view(crate::support::blank_session());
    h.state_mut().run("view.split", json!({"cell": "B3"})).unwrap();
    h.run_steps(3);
    let panes = h.state().grid.geo.as_ref().unwrap().split_panes();
    let bottom_right = panes.iter().find(|(v, c, _)| *v == 1 && *c == 1).unwrap().2;
    let before = h.state().view().split.unwrap();
    h.input_mut().events.push(Event::PointerMoved(bottom_right.center()));
    h.run_steps(1);
    h.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(-30.0, -40.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    h.run_steps(3);
    let after = h.state().view().split.unwrap();
    assert_ne!(after.y[1], before.y[1], "the bottom pane row scrolls");
    assert_ne!(after.x[1], before.x[1], "the right pane column scrolls");
    assert_eq!(after.y[0], before.y[0], "the top pane row stays put");
    assert_eq!(after.x[0], before.x[0], "the left pane column stays put");
    let geo = h.state().grid.geo.as_ref().unwrap();
    assert_eq!(geo.split_origins_y[1], after.y[1], "both bottom panes share the vertical position");
    assert_eq!(geo.split_origins_x[1], after.x[1], "both right panes share the horizontal position");
}

#[test]
fn split_measures_panes_from_the_screen_and_keeps_the_scroll() {
    let mut h = on_view(crate::support::blank_session());
    let (row500, row505, col2) = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        (sh.row_top(500) as f32, sh.row_top(505) as f32, sh.col_left(2) as f32)
    };
    h.state_mut().run("selection.set", json!({"cell": "C506"})).unwrap();
    h.state_mut().view_mut().unwrap().scroll = vec2(0.0, row500);
    h.state_mut().grid.ensure_visible = false;
    h.run_steps(2);
    let expected = {
        let app = h.state();
        let sh = app.session.active().unwrap().wb.active().unwrap();
        app.grid.geo.as_ref().unwrap().cell_rect(sh, CellRef::parse("C506").unwrap()).min
    };
    press_split(&mut h);
    {
        let app = h.state();
        let sh = app.session.active().unwrap().wb.active().unwrap();
        let geo = app.grid.geo.as_ref().unwrap();
        assert!((geo.split_x().unwrap() - expected.x).abs() < 2.0, "bar at the selected cell on screen");
        assert!((geo.split_y().unwrap() - expected.y).abs() < 2.0);
        assert!(geo.split_y().unwrap() < geo.cells.bottom(), "bar stays on screen");
        assert_eq!(sh.split_pane.as_ref().unwrap().top_left, Some(CellRef::parse("C506").unwrap()));
        let split = app.view().split.unwrap();
        assert!((split.y[0] - row500).abs() < 1.0, "top pane keeps showing row 501");
        assert!((split.y[1] - row505).abs() < 1.0, "bottom pane starts at the selected cell");
        assert_eq!(split.x[0], 0.0);
        assert!((split.x[1] - col2).abs() < 1.0, "right pane starts at the selected column");
    }

    // An off-screen selected cell divides in the middle.
    h.state_mut().run("view.split", json!({})).unwrap();
    h.state_mut().run("selection.set", json!({"cell": "A1"})).unwrap();
    h.state_mut().view_mut().unwrap().scroll = vec2(0.0, row500);
    h.state_mut().grid.ensure_visible = false;
    h.run_steps(3);
    press_split(&mut h);
    let geo = h.state().grid.geo.as_ref().unwrap();
    assert!((geo.split_x().unwrap() - geo.cells.center().x).abs() < 2.0);
    assert!((geo.split_y().unwrap() - geo.cells.center().y).abs() < 2.0);

    // A cell in the first visible row and column also divides in the middle.
    h.state_mut().run("view.split", json!({})).unwrap();
    let col3 = h.state().session.active().unwrap().wb.active().unwrap().col_left(3) as f32;
    h.state_mut().run("selection.set", json!({"cell": "D501"})).unwrap();
    h.state_mut().view_mut().unwrap().scroll = vec2(col3, row500);
    h.state_mut().grid.ensure_visible = false;
    h.run_steps(3);
    press_split(&mut h);
    let geo = h.state().grid.geo.as_ref().unwrap();
    assert!((geo.split_x().unwrap() - geo.cells.center().x).abs() < 2.0);
    assert!((geo.split_y().unwrap() - geo.cells.center().y).abs() < 2.0);
}

#[test]
fn dragging_a_split_bar_uses_screen_distance_and_keeps_scroll() {
    let mut h = on_view(crate::support::blank_session());
    h.state_mut().run("view.split", json!({"cell": "B3"})).unwrap();
    h.run_steps(3);
    let before = h.state().view().split.unwrap();
    let (bar_x, y, old_width) = {
        let app = h.state();
        let geo = app.grid.geo.as_ref().unwrap();
        (geo.split_x().unwrap(), geo.cells.top() + 80.0, app.session.active().unwrap().wb.active().unwrap().split_pane.as_ref().unwrap().x)
    };
    drag(&mut h, pos2(bar_x, y), pos2(bar_x + 70.0, y));
    let after = h.state().view().split.unwrap();
    let app = h.state();
    let geo = app.grid.geo.as_ref().unwrap();
    assert!((geo.split_x().unwrap() - (bar_x + 70.0)).abs() < 2.0, "bar follows the pointer's screen distance");
    assert_ne!(app.session.active().unwrap().wb.active().unwrap().split_pane.as_ref().unwrap().x, old_width);
    assert_eq!(after.x, before.x, "left and right scroll positions stay");
    assert_eq!(after.y, before.y, "top and bottom scroll positions stay");
}

#[test]
fn split_geo_reads_headings_in_the_pane_under_the_point() {
    let mut h = on_view(crate::support::blank_session());
    h.state_mut().run("view.split", json!({"cell": "B3"})).unwrap();
    h.run_steps(3);
    let (col5, row4) = {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        (sh.col_left(5) as f32, sh.row_top(4) as f32)
    };
    {
        let split = h.state_mut().view_mut().unwrap().split.as_mut().unwrap();
        split.x[1] = col5;
        split.y[1] = row4;
    }
    h.run_steps(2);
    let app = h.state();
    let sh = app.session.active().unwrap().wb.active().unwrap();
    let geo = app.grid.geo.as_ref().unwrap();
    let sx = geo.split_x().unwrap();
    let sy = geo.split_y().unwrap();
    assert_eq!(geo.col_at(sh, geo.cells.left() + 5.0), 0);
    assert_eq!(geo.col_at(sh, sx + 5.0), 5, "right column heading uses the right pane");
    assert_eq!(geo.row_at(sh, geo.cells.top() + 5.0), 0);
    assert_eq!(geo.row_at(sh, sy + 5.0), 4, "bottom row heading uses the bottom pane");
}

#[test]
fn split_panes_paint_and_click_objects_in_each_pane() {
    let mut s = crate::support::blank_session();
    let ink = s.execute("draw.stroke", json!({"points": [[40, 70], [90, 70]], "color": "#AA1122", "width": 2.0})).unwrap();
    assert!(ink["shape"].is_number());
    let shape = s.execute("insert.shape", json!({"kind": "rectangle", "at": "E5"})).unwrap()["shape"].as_u64().unwrap() as u32;
    let mut h = on_view(s);
    h.state_mut().run("view.split", json!({"cell": "B3"})).unwrap();
    h.run_steps(3);
    let red = Color32::from_rgb(0xAA, 0x11, 0x22);
    let ink_paths = h
        .output()
        .shapes
        .iter()
        .filter(|s| match &s.shape {
            Shape::Path(p) => matches!(p.stroke.color, ColorMode::Solid(c) if c == red),
            _ => false,
        })
        .count();
    assert_eq!(ink_paths, 2, "the ink crossing the bar is painted in both panes");

    // Make the top-left pane active, then click the shape shown in the bottom-right pane.
    let (tl_click, shape_center) = {
        let app = h.state();
        let sh = app.session.active().unwrap().wb.active().unwrap();
        let geo = app.grid.geo.as_ref().unwrap();
        let tl = geo.pane_geo(0, 0).unwrap();
        let br = geo.pane_geo(1, 1).unwrap();
        let a = sh.shapes.iter().find(|s| s.id == shape).unwrap().anchor;
        let center = pos2(br.x(sh, a.cell.col) + (a.dx + a.width / 2.0) * br.z, br.y(sh, a.cell.row) + (a.dy + a.height / 2.0) * br.z);
        (pos2(tl.cells.left() + 5.0, tl.cells.top() + 5.0), center)
    };
    click(&mut h, tl_click);
    assert_eq!(h.state().view().split.unwrap().active, (0, 0));
    click(&mut h, shape_center);
    assert_eq!(h.state().selected_object, Some(ObjRef::new(ObjKind::Shape, shape)));
}

#[test]
fn split_and_freeze_replace_each_other() {
    let mut session = crate::support::blank_session();
    session.execute("selection.set", json!({"cell": "B3"})).unwrap();
    session.execute("view.freezePanes", json!({"cell": "B3"})).unwrap();
    let mut h = on_view(session);
    press_split(&mut h);
    {
        let sh = h.state().session.active().unwrap().wb.active().unwrap();
        assert!(sh.split_pane.is_some());
        assert!(sh.freeze.is_none(), "Split clears the freeze");
    }
    h.state_mut().run("view.freezePanes", json!({"cell": "B3"})).unwrap();
    h.run_steps(3);
    let sh = h.state().session.active().unwrap().wb.active().unwrap();
    assert!(sh.freeze.is_some());
    assert!(sh.split_pane.is_none(), "Freeze clears the split");
}
