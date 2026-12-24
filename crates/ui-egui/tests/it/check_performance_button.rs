//! Review › Check Performance opens the Workbook Performance pane, reports the empties outside
//! the used rectangle, optimizes one sheet in one undo step, and undo restores it.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn session() -> Session {
    let mut s = crate::support::blank_session();
    s.execute("cell.set", json!({"cell": "A1", "input": "a"})).unwrap();
    s.execute("cell.set", json!({"cell": "C3", "input": "b"})).unwrap();
    // B2 is inside the rectangle A1:C3; Z100:AA101 is far outside it.
    s.execute("home.formatCells", json!({"range": "B2", "style": {"font": {"bold": true}}})).unwrap();
    s.execute("home.formatCells", json!({"range": "Z100:AA101", "style": {"font": {"bold": true}}})).unwrap();
    s
}

fn on_review(session: Session) -> Harness {
    let mut app = crate::common::app(session);
    app.ui.ribbon_tab = "Review".into();
    let size = egui::vec2(6000.0, 800.0);
    let mut h = crate::common::harness_with(crate::common::builder().with_size(size), app, 3);
    h.state_mut().ui.ribbon_tab = "Review".into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, "Review");
    h
}

fn click(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(Role::Button, label)
        .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .click();
    h.run_steps(4);
}

fn bold(h: &Harness, cell: &str) -> bool {
    let d = h.state().session.doc().unwrap();
    let sh = d.wb.active().unwrap();
    let at = CellRef::parse(cell).unwrap();
    d.wb.styles.get(sh.style_id(at)).font.bold
}

#[test]
fn check_performance_reports_optimizes_and_undoes() {
    let mut h = on_review(session());
    assert!(h.state().grid.pane.is_none());
    click(&mut h, "Check Performance");
    assert_eq!(h.state().grid.pane.as_deref(), Some("performance"));
    assert!(h.query_by_label("Workbook Performance").is_some());
    assert!(h.query_by_label("4 empty cells with formatting can be optimized.").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "Optimize Sheet").is_some());

    let before = h.state().session.doc().unwrap().undo.len();
    click(&mut h, "Optimize Sheet");
    assert!(!bold(&h, "Z100") && !bold(&h, "AA101"), "far empty cells lose their formatting");
    assert!(bold(&h, "B2"), "formatting inside the used rectangle stays");
    assert_eq!(h.state().session.doc().unwrap().wb.active().unwrap().value(CellRef::parse("A1").unwrap()).display(), "a");
    assert_eq!(h.state().session.doc().unwrap().undo.len(), before + 1, "one undo step");
    assert!(h.query_by_label("Nothing to optimize on this sheet.").is_some(), "the pane updates after the change");

    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(3);
    assert!(bold(&h, "Z100") && bold(&h, "AA101"), "undo brings the formatting back");
}
