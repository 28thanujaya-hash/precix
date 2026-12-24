//! View › Split divides the grid into independently scrolling panes.

use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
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
fn the_wheel_scrolls_only_the_pane_under_the_pointer() {
    let mut h = on_view(crate::support::blank_session());
    h.state_mut().run("view.split", json!({"cell": "B3"})).unwrap();
    h.run_steps(3);
    let panes = h.state().grid.geo.as_ref().unwrap().split_panes();
    let bottom_right = panes.iter().find(|(v, c, _)| *v == 1 && *c == 1).unwrap().2;
    let before = h.state().view().split.unwrap().origins;
    h.input_mut().events.push(Event::PointerMoved(bottom_right.center()));
    h.run_steps(1);
    h.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, -40.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    h.run_steps(3);
    let after = h.state().view().split.unwrap().origins;
    assert_ne!(after[1][1], before[1][1], "the wheel moves the pointer's pane");
    for (v, c) in [(0, 0), (0, 1), (1, 0)] {
        assert_eq!(after[v][c], before[v][c], "pane {v},{c} stays put");
    }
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
