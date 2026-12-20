//! Ribbon buttons whose command needs a choice ask for it, act on the selected object only, and
//! never answer a plain click with a command's parameter error.

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::Session;
use gridcraft_engine::model::{ObjKind, ObjRef};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn sales() -> Session {
    let mut s = crate::support::blank_session();
    s.execute(
        "range.setValues",
        json!({"range": "A1", "values": [["Region", "Sales", "Units"], ["East", 10, 1], ["West", 20, 2], ["North", 30, 3], ["East", 5, 4]]}),
    )
    .unwrap();
    s.execute("selection.set", json!({"range": "B2"})).unwrap();
    s
}

fn on_tab(session: Session, tab: &str, selected: Option<ObjRef>) -> Harness {
    let mut app = crate::common::app(session);
    app.selected_object = selected;
    app.ui.ribbon_tab = tab.into();
    // Wide enough for the widest tab, so every button can be pressed.
    let size = egui::vec2(6000.0, 800.0);
    let mut h = crate::common::harness_with(crate::common::builder().with_size(size), app, 3);
    h.state_mut().ui.ribbon_tab = tab.into();
    h.run_steps(3);
    assert_eq!(h.state().ui.ribbon_tab, tab);
    h
}

/// Clicks the button `label`: the topmost one, as a pane beside the sheet may repeat a ribbon name.
fn click(h: &mut Harness, label: &str) {
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, label).min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).unwrap().click();
    h.run_steps(4);
}

fn chart(s: &mut Session) -> u32 {
    s.execute("insert.chart", json!({"type": "column"})).unwrap()["chart"].as_u64().unwrap() as u32
}

/// Presses every button in the ribbon card of `tab` and reports the ones that showed an error.
fn press_all(session: impl Fn() -> Session, tab: &str, selected: Option<ObjRef>) -> Vec<String> {
    let mut h = on_tab(session(), tab, selected);
    // The large buttons span the card, so the small ones between their top and bottom are on it too.
    let band = h
        .get_all_by_role(egui::accesskit::Role::Button)
        .map(|n| n.rect())
        .filter(|r| r.height() > 60.0 && r.height() < 90.0)
        .fold(egui::Rangef::NOTHING, |b, r| egui::Rangef::new(b.min.min(r.min.y), b.max.max(r.max.y)));
    let labels: Vec<String> = h
        .get_all_by_role(egui::accesskit::Role::Button)
        .filter(|n| {
            let r = n.rect();
            r.min.y >= band.min && r.max.y <= band.max && !n.accesskit_node().is_disabled()
        })
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    assert!(!labels.is_empty(), "{tab}: no buttons found");
    let mut wrong = Vec::new();
    for label in labels {
        h = on_tab(session(), tab, selected);
        click(&mut h, &label);
        let app = h.state();
        let shown = app.message.as_ref().map(|m| m.1.clone()).or(app.toast.as_ref().map(|t| t.0.clone())).unwrap_or_default();
        if shown.contains('`') || shown.contains("not available right now") {
            wrong.push(format!("{tab} > {label}: {shown}"));
        }
    }
    wrong
}

#[test]
fn no_button_answers_a_click_with_a_parameter_error() {
    let mut wrong = Vec::new();
    for tab in ["Insert", "Page Layout", "Data", "Review", "View", "Automate"] {
        wrong.extend(press_all(sales, tab, None));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn no_contextual_button_answers_a_click_with_a_parameter_error() {
    let with_chart = || {
        let mut s = sales();
        chart(&mut s);
        s
    };
    let id = with_chart().active().unwrap().wb.active().unwrap().charts[0].id;
    let mut wrong = Vec::new();
    for tab in ["Chart Design", "Format"] {
        wrong.extend(press_all(with_chart, tab, Some(ObjRef::new(ObjKind::Chart, id))));
    }
    let with_pivot = || {
        let mut s = sales();
        s.execute("insert.pivotTable", json!({"rows": ["Region"], "values": ["Sales", "Units"]})).unwrap();
        s.execute("selection.set", json!({"range": "A4"})).unwrap();
        s
    };
    for tab in ["PivotTable Analyze", "Design"] {
        wrong.extend(press_all(with_pivot, tab, None));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn consolidate_asks_for_ranges_and_adds_them_up() {
    let mut h = on_tab(sales(), "Data", None);
    h.state_mut().session.execute("selection.set", json!({"range": "H1"})).unwrap();
    click(&mut h, "Consolidate...");
    let d = h.state_mut().dialog.as_mut().expect("the Consolidate box opens");
    assert_eq!(d.name(), "consolidate");
    d.values.insert("sources".into(), json!("A1:C4; A1:C4"));
    h.run_steps(2);
    click(&mut h, "   OK   ");
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
    let wb = &h.state().session.active().unwrap().wb;
    assert_eq!(wb.active().unwrap().value(gridcraft_engine::core::CellRef::parse("I2").unwrap()).display(), "20");
}

#[test]
fn arrange_buttons_are_grey_without_a_selected_object() {
    let h = on_tab(sales(), "Page Layout", None);
    for label in ["Bring Forward", "Send Backward", "Rotate", "Align"] {
        assert!(h.get_by_role_and_label(egui::accesskit::Role::Button, label).accesskit_node().is_disabled(), "{label}");
    }
}

#[test]
fn rotate_turns_the_selected_shape_and_a_chart_cannot_turn() {
    let mut s = sales();
    let first = s.execute("insert.shape", json!({"kind": "rectangle"})).unwrap()["shape"].as_u64().unwrap() as u32;
    s.execute("insert.shape", json!({"kind": "ellipse"})).unwrap();
    let mut h = on_tab(s, "Shape Format", Some(ObjRef::new(ObjKind::Shape, first)));
    click(&mut h, "Rotate");
    click(&mut h, "Rotate Right 90°");
    let angles: Vec<f32> = h.state().session.active().unwrap().wb.active().unwrap().shapes.iter().map(|s| s.rotation).collect();
    assert_eq!(angles, [90.0, 0.0]);

    let mut s = sales();
    let id = chart(&mut s);
    let h = on_tab(s, "Format", Some(ObjRef::new(ObjKind::Chart, id)));
    assert!(h.get_by_role_and_label(egui::accesskit::Role::Button, "Rotate").accesskit_node().is_disabled());
}

#[test]
fn field_settings_asks_which_value_field_and_changes_it() {
    let mut s = sales();
    s.execute("insert.pivotTable", json!({"rows": ["Region"], "values": ["Sales", "Units"]})).unwrap();
    s.execute("selection.set", json!({"range": "A4"})).unwrap();
    let mut h = on_tab(s, "PivotTable Analyze", None);
    click(&mut h, "Field Settings");
    click(&mut h, "Sum of Units");
    h.state_mut().dialog.as_mut().expect("the settings open").values.insert("func".into(), json!("max"));
    h.run_steps(2);
    click(&mut h, "   OK   ");
    let pivot = &h.state().session.active().unwrap().wb.active().unwrap().pivots[0];
    assert_eq!(pivot.values[0].func, gridcraft_engine::model::PivotFunc::Sum);
    assert_eq!(pivot.values[1].func, gridcraft_engine::model::PivotFunc::Max);
}

#[test]
fn pivot_chart_without_a_pivot_offers_one_and_charts_it() {
    let mut h = on_tab(sales(), "Insert", None);
    // The button on the ribbon, not the copy in the PivotTable menu.
    click(&mut h, "PivotChart");
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name()), Some("recommendedPivots"));
    click(&mut h, "Sum of Sales by Region");
    assert!(h.state().message.is_none(), "{:?}", h.state().message);
    let wb = &h.state().session.active().unwrap().wb;
    let sheet = wb.active().unwrap();
    assert_eq!((sheet.pivots.len(), sheet.charts.len()), (1, 1));
}

/// What the app cannot do yet stays on the ribbon, grey, so the missing work can be seen.
#[test]
fn unbuilt_features_stay_on_the_ribbon_in_grey() {
    for (tab, label) in [("Home", "Office Clipboard"), ("Insert", "Forms"), ("Page Layout", "Effects"), ("View", "Split"), ("Help", "Show Training")]
    {
        let h = on_tab(sales(), tab, None);
        let button = h.get_by_role_and_label(egui::accesskit::Role::Button, label);
        assert!(button.accesskit_node().is_disabled(), "{tab} > {label} cannot be pressed");
    }
}

/// No button ever leaves the ribbon: every one in `kept_buttons.txt` (`tab|label`) is still there, working or grey.
#[test]
fn no_button_leaves_the_ribbon() {
    use egui_kittest::kittest::By;
    use std::collections::{BTreeMap, BTreeSet};
    let plain = |text: &str| text.replace('\n', " ").replace('…', "...").replace('\u{2011}', "-").trim().to_lowercase();
    let mut kept: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for line in include_str!("../../src/ribbon/kept_buttons.txt").lines() {
        let (tab, label) = line.split_once('|').unwrap();
        kept.entry(tab).or_default().push(label);
    }
    let mut missing = Vec::new();
    for (tab, labels) in kept {
        let mut s = sales();
        let selected = match tab {
            "Chart Design" | "Format" => Some(ObjRef::new(ObjKind::Chart, chart(&mut s))),
            "Shape Format" => {
                let id = s.execute("insert.shape", json!({"kind": "rectangle"})).unwrap()["shape"].as_u64().unwrap();
                Some(ObjRef::new(ObjKind::Shape, id as u32))
            }
            "Table Design" | "Slicer" => {
                s.execute("insert.table", json!({"range": "A1:C5"})).unwrap();
                if tab == "Slicer" {
                    s.execute("table.insertSlicer", json!({"column": "Region"})).unwrap();
                }
                s.active().unwrap().wb.active().unwrap().slicers.first().map(|slicer| ObjRef::new(ObjKind::Slicer, slicer.id))
            }
            "PivotTable Analyze" | "Design" => {
                s.execute("insert.pivotTable", json!({"rows": ["Region"], "values": ["Sales"]})).unwrap();
                s.execute("selection.set", json!({"range": "A4"})).unwrap();
                None
            }
            _ => None,
        };
        let h = on_tab(s, tab, selected);
        let shown: BTreeSet<String> =
            h.query_all(By::new().predicate(|n| n.label().is_some())).filter_map(|n| n.accesskit_node().label()).map(|l| plain(&l)).collect();
        missing.extend(labels.into_iter().filter(|label| !shown.contains(&plain(label))).map(|label| format!("{tab}|{label}")));
    }
    assert!(missing.is_empty(), "left the ribbon:\n{}", missing.join("\n"));
}

/// Sparkline › Show: High Point marks the highest value in its own colour, and a second press takes it off.
#[test]
fn high_point_and_marker_color_change_the_sparkline() {
    let mut s = sales();
    s.execute("insert.sparkline", json!({"range": "C2:C4", "location": "H2", "type": "line"})).unwrap();
    s.execute("selection.set", json!({"range": "H2"})).unwrap();
    let mut h = on_tab(s, "Insert", None);
    let points = |h: &Harness| h.state().session.active().unwrap().wb.active().unwrap().sparklines[0].points;
    assert!(points(&h).is_plain());
    click(&mut h, "High Point");
    assert!(points(&h).high.on && !points(&h).low.on);
    click(&mut h, "High Point");
    assert!(!points(&h).high.on);
    click(&mut h, "Marker Color");
    click(&mut h, "Green");
    assert_eq!(points(&h).markers, gridcraft_engine::model::Color::from_hex("#70AD47"));
    assert!(h.state().session.active().unwrap().wb.active().unwrap().sparklines[0].markers, "the markers show");
}
