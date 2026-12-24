//! View › Synchronous Scrolling: a toggle that scrolls both side-by-side windows by the same
//! distance, and stays grey while no two windows are shown side by side.

use egui::accesskit::{Role, Toggled};
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_ui_egui::SheetApp;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn view_harness() -> Harness {
    let mut app = crate::common::app(crate::support::blank_session());
    app.ui.ribbon_tab = "View".into();
    let mut h = crate::common::harness_with(crate::common::builder().with_size(egui::vec2(6000.0, 800.0)).with_step_dt(1.0 / 60.0), app, 4);
    h.state_mut().ui.ribbon_tab = "View".into();
    h.run_steps(3);
    h
}

fn wheel(h: &mut Harness, delta_y: f32) {
    let over_grid = h.state().grid.rect.unwrap().center();
    h.input_mut().events.push(Event::PointerMoved(over_grid));
    h.run_steps(2);
    h.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        source: MouseWheelSource::Unknown,
        delta: vec2(0.0, delta_y),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(4);
}

#[test]
fn synchronous_scrolling_scrolls_both_side_by_side_windows_without_editing() {
    let mut h = view_harness();
    let sync = h.get_by_role_and_label(Role::Button, "Synchronous Scrolling");
    assert!(sync.accesskit_node().is_disabled(), "with one window there is nothing to scroll together");
    h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
    h.get_by_role_and_label(Role::Button, "Synchronous Scrolling").hover();
    h.run_steps(6);
    assert!(h.query_by_label_contains("Arrange two windows side by side first").is_some(), "the grey button's tip says why");

    let first = h.state().session.active_window().unwrap();
    {
        let d = h.state().session.active().unwrap();
        assert!(!d.is_dirty());
    }
    let before_wb = h.state().session.active().unwrap().wb.clone();
    let (before_revision, before_undo, before_dirty) = {
        let d = h.state().session.active().unwrap();
        (d.revision, d.undo.len(), d.is_dirty())
    };

    h.get_by_role_and_label(Role::Button, "View Side by Side").click();
    h.run_steps(4);
    let second = h.state().session.active_window().unwrap();
    assert_ne!(first, second, "View Side by Side opened and showed a second window");
    assert_eq!(h.state().session.windows().len(), 2);

    let sync = h.get_by_role_and_label(Role::Button, "Synchronous Scrolling");
    assert!(!sync.accesskit_node().is_disabled(), "two windows side by side enable the toggle");
    sync.click();
    h.run_steps(4);
    assert_eq!(
        h.get_by_role_and_label(Role::Button, "Synchronous Scrolling").accesskit_node().toggled(),
        Some(Toggled::True),
        "the toggle looks pressed while on"
    );

    let sheet_uid = h.state().session.active().unwrap().wb.active().unwrap().uid.get();
    let before_second = h.state().view().scroll;
    let before_first = h.state().views.get(&(first, sheet_uid)).copied().unwrap_or_default().scroll;
    wheel(&mut h, -90.0);
    let after_second = h.state().view().scroll;
    let after_first = h.state().views.get(&(first, sheet_uid)).copied().unwrap_or_default().scroll;
    let moved_second = after_second - before_second;
    let moved_first = after_first - before_first;
    assert!(moved_second.y > 0.0, "the wheel scrolled the active window: {moved_second:?}");
    assert!((moved_first.x - moved_second.x).abs() < 0.5, "the other window moved the same width: {moved_first:?} vs {moved_second:?}");
    assert!((moved_first.y - moved_second.y).abs() < 0.5, "the other window moved the same height: {moved_first:?} vs {moved_second:?}");

    h.get_by_role_and_label(Role::Button, "Synchronous Scrolling").click();
    h.run_steps(4);
    assert_eq!(h.get_by_role_and_label(Role::Button, "Synchronous Scrolling").accesskit_node().toggled(), Some(Toggled::False));
    let first_before = h.state().views.get(&(first, sheet_uid)).copied().unwrap_or_default().scroll;
    let second_before = h.state().view().scroll;
    wheel(&mut h, -90.0);
    assert!(h.state().view().scroll.y > second_before.y, "the active window still scrolls on its own");
    assert_eq!(
        h.state().views.get(&(first, sheet_uid)).copied().unwrap_or_default().scroll,
        first_before,
        "with the toggle off the other window stays put"
    );

    let d = h.state().session.active().unwrap();
    assert!(std::sync::Arc::ptr_eq(&d.wb, &before_wb), "scrolling did not change the workbook");
    assert_eq!(d.revision, before_revision, "no new revision");
    assert_eq!(d.undo.len(), before_undo, "no undo step");
    assert_eq!(d.is_dirty(), before_dirty, "no unsaved change");
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
}
