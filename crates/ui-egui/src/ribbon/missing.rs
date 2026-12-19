//! Ribbon buttons for commands that had none on their tab.
//!
//! A button here either does its job or, for a feature the app does not have yet, stays grey and
//! says so: the ribbon shows what is still to be built.

use serde_json::{Value, json};

use super::controls::{act, menu_items, sep, theme_colors};
use super::{Icon, SheetApp, Ui, big_button};
use gridcraft_engine::model::ObjKind;

fn go(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, id: &str, params: Value) {
    if big_button(ui, icon, label, label, false).clicked() {
        act(app, id, params);
    }
}

fn dialog(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, id: &str, params: Value) {
    if big_button(ui, icon, label, label, false).clicked() {
        app.open_dialog(id, params);
    }
}

fn menu(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, rows: &[(&str, &str, Value)]) {
    let button = big_button(ui, icon, label, label, true);
    egui::Popup::menu(&button).show(|ui| menu_items(app, ui, rows));
}

/// `key` of the selected object set from a menu of sizes.
fn size_menu(app: &mut SheetApp, ui: &mut Ui, label: &str, key: &str) {
    let rows: Vec<(String, Value)> = [80, 120, 180, 240, 360].iter().map(|n| (format!("{n} pt"), json!(n))).collect();
    let button = big_button(ui, Icon::PageLayout, label, label, true);
    egui::Popup::menu(&button).show(|ui| {
        for (name, value) in &rows {
            if ui.button(name).clicked() {
                ui.close();
                let mut params = object_params(app);
                params[key] = value.clone();
                act(app, "object.move", params);
            }
        }
    });
}

/// Height and Width of the selected object, and how it moves with the cells under it.
fn size_group(app: &mut SheetApp, ui: &mut Ui) {
    size_menu(app, ui, "Height", "height");
    size_menu(app, ui, "Width", "width");
    let button = big_button(ui, Icon::Settings, "Object\nProperties", "Object Properties", true);
    egui::Popup::menu(&button).show(|ui| {
        for (label, mode) in [
            ("Move and size with cells", "moveAndSize"),
            ("Move but don't size with cells", "moveOnly"),
            ("Don't move or size with cells", "absolute"),
        ] {
            if ui.button(app.ui.language.tr(label)).clicked() {
                ui.close();
                let mut params = object_params(app);
                params["mode"] = json!(mode);
                act(app, "object.setAnchorMode", params);
            }
        }
    });
}

pub(super) fn object_params(app: &SheetApp) -> Value {
    match app.selected_object {
        Some(object) => json!({"kind": object.kind.name(), "id": object.id, "ids": [object.id]}),
        None => json!({}),
    }
}

pub(super) fn home(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    menu(
        app,
        ui,
        Icon::Settings,
        "Format Cell\nOptions",
        &[
            ("Format Cell Number", "dialog:formatCells", json!({"tab": "Number"})),
            ("Format Cell Alignment", "dialog:formatCells", json!({"tab": "Alignment"})),
            ("Format Cell Font", "dialog:formatCells", json!({"tab": "Font"})),
        ],
    );
}

/// Insert: the options of the sparkline in the active cell. Grey when that cell has none.
pub(super) fn insert(app: &mut SheetApp, ui: &mut Ui) {
    let here = app.session.active().is_some_and(|d| d.wb.active().is_some_and(|s| s.sparklines.iter().any(|x| x.cell == d.selection.active)));
    ui.add_enabled_ui(here, |ui| {
        let button = big_button(ui, Icon::Sparkline, "Sparkline\nOptions", "Select a cell that has a sparkline first", true);
        egui::Popup::menu(&button).show(|ui| {
            menu_items(
                app,
                ui,
                &[
                    ("Line", "insert.sparkline", json!({"update": true, "type": "line"})),
                    ("Column", "insert.sparkline", json!({"update": true, "type": "column"})),
                    ("Win/Loss", "insert.sparkline", json!({"update": true, "type": "winLoss"})),
                    ("-", "", json!(null)),
                    ("Show Markers", "insert.sparkline", json!({"update": true, "markers": true})),
                    ("Hide Markers", "insert.sparkline", json!({"update": true, "markers": false})),
                    ("-", "", json!(null)),
                ],
            );
            if let Some(color) = crate::widgets::color_palette(ui, &theme_colors(app), "Automatic") {
                let color = if color == "none" { json!("#5B9BD5") } else { json!(color) };
                act(app, "insert.sparkline", json!({"update": true, "color": color}));
                ui.close();
            }
        });
    });
}

pub(super) fn draw(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    go(app, ui, Icon::Pen, "Brush\nPen", "draw.pen", json!({"on": true, "color": "#1F4E79", "width": 4.5}));
    go(app, ui, Icon::Pen, "Fountain\nPen", "draw.pen", json!({"on": true, "color": "#000000", "width": 2.25}));
    go(app, ui, Icon::Pen, "Pencil", "draw.pen", json!({"on": true, "color": "#5B5B5B", "width": 1.25}));
}

pub(super) fn data(app: &mut SheetApp, ui: &mut Ui) {
    dialog(app, ui, Icon::Table, "Consolidate...", "consolidate", json!({}));
    super::controls::run_button(app, ui, Icon::Table, "From\nTable/Range", "data.fromTableRange");
    dialog(app, ui, Icon::Sheet, "Queries &\nConnections", "queries", json!({}));
    super::controls::run_button(app, ui, Icon::Redo, "Refresh\nAll", "data.refreshAll");
    dialog(app, ui, Icon::Settings, "Properties", "workbookProperties", json!({}));
}

pub(super) fn view(app: &mut SheetApp, ui: &mut Ui) {
    if big_button(ui, Icon::Sheet, "View Side\nby Side", "Shows two windows of this workbook next to each other", false).clicked() {
        if app.session.windows().iter().filter(|w| !w.hidden).count() < 2 {
            act(app, "view.newWindow", json!({}));
        }
        act(app, "view.arrangeAll", json!({"arrange": "vertical"}));
    }
    dialog(app, ui, Icon::Book, "Custom\nViews...", "customViews", json!({}));
    let mut on = app.ui.highlight_active_row;
    if ui.checkbox(&mut on, app.ui.language.tr("Focus Row")).on_hover_text(app.ui.language.tr("Highlights the row of the selected cell")).changed() {
        act(app, "options.highlightActiveRow", json!({"on": on}));
    }
}

pub(super) fn help(app: &mut SheetApp, ui: &mut Ui) {
    dialog(app, ui, Icon::Search, "Help", "commandSearch", json!({}));
}

pub(super) fn slicer(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    dialog(app, ui, Icon::Settings, "Slicer\nCaption", "slicerCaption", json!({}));
    let id = app.selected_object.filter(|o| o.kind == ObjKind::Slicer).map(|o| o.id);
    let button = big_button(ui, Icon::Table, "Columns", "Columns", true);
    egui::Popup::menu(&button).show(|ui| {
        for n in 1..=5 {
            if ui.button(n.to_string()).clicked() {
                ui.close();
                act(app, "slicer.set", json!({"slicer": id, "columns": n}));
            }
        }
    });
    size_group(app, ui);
}

pub(super) fn chart_design(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    let Some(id) = app.selected_chart() else { return };
    let button = big_button(ui, Icon::Chart, "Chart\nStyles", "Chart Styles", true);
    egui::Popup::menu(&button).show(|ui| {
        for n in 1u32..=8 {
            if ui.button(format!("Style {n}")).clicked() {
                ui.close();
                act(app, "chart.set", json!({"chart": id, "style": n}));
            }
        }
    });
}

pub(super) fn format_chart(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    size_group(app, ui);
}

pub(super) fn shape_format(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    size_group(app, ui);
    if app.selected_object.is_some_and(|o| o.kind == ObjKind::Shape) {
        shape_styles(app, ui);
        edit_shape(app, ui);
    }
}

pub(super) fn pivot_analyze(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    menu(
        app,
        ui,
        Icon::Table,
        "Field\nHeaders",
        &[
            ("Show field headers", "pivot.layout", json!({"showHeaders": true})),
            ("Hide field headers", "pivot.layout", json!({"showHeaders": false})),
        ],
    );
    dialog(app, ui, Icon::Function, "Calculated\nField...", "pivotCalculatedField", json!({}));
}

fn shape_styles(app: &mut SheetApp, ui: &mut Ui) {
    let button = big_button(ui, Icon::Shapes, "Shape\nStyles", "Shape Styles", true);
    let rows = [("Blue", "#5B9BD5", "#2F5496"), ("Orange", "#ED7D31", "#C65911"), ("Green", "#70AD47", "#548235"), ("Gray", "#7F7F7F", "#595959")];
    egui::Popup::menu(&button).show(|ui| {
        for (name, fill, line) in rows {
            if ui.button(name).clicked() {
                ui.close();
                for (id, color) in [("chart.shapeFill", fill), ("chart.shapeOutline", line)] {
                    let mut params = object_params(app);
                    params["color"] = json!(color);
                    act(app, id, params);
                }
            }
        }
    });
}

/// Edit Shape › Change Shape: the selected shape keeps its place, size, colours and text.
fn edit_shape(app: &mut SheetApp, ui: &mut Ui) {
    let button = big_button(ui, Icon::Shapes, "Edit\nShape", "Change the selected shape to another one", true);
    egui::Popup::menu(&button).show(|ui| {
        for (label, kind) in [
            ("Rectangle", "rectangle"),
            ("Rounded Rectangle", "roundedRectangle"),
            ("Oval", "ellipse"),
            ("Triangle", "triangle"),
            ("Line", "line"),
            ("Arrow", "arrow"),
        ] {
            if ui.button(app.ui.language.tr(label)).clicked() {
                ui.close();
                act(app, "shape.setKind", json!({"id": app.selected_object.map(|o| o.id), "kind": kind}));
            }
        }
    });
}

/// The buttons of `tab` whose feature the app does not have yet.
fn unbuilt(tab: &str) -> &'static [(Icon, &'static str)] {
    match tab {
        "Home" => &[(Icon::Plus, "Add-ins"), (Icon::Note, "Office\nClipboard")],
        "Insert" => &[
            (Icon::Checkbox, "Forms"),
            (Icon::Sparkline, "First\nPoint"),
            (Icon::Sparkline, "Last\nPoint"),
            (Icon::Sparkline, "High\nPoint"),
            (Icon::Sparkline, "Low\nPoint"),
            (Icon::Sparkline, "Negative\nPoints"),
        ],
        "Draw" => &[
            (Icon::Shapes, "Lasso\nSelect"),
            (Icon::Pen, "Action\nPen"),
            (Icon::Redo, "Can't\nRepeat"),
            (Icon::Pen, "Ink\nReplay"),
            (Icon::Function, "Ink to\nMath"),
        ],
        "Page Layout" => &[(Icon::Theme, "Effects"), (Icon::Picture, "Background..."), (Icon::Group, "Group")],
        "Formulas" => &[(Icon::Function, "Insert\nPython"), (Icon::Script, "Editor"), (Icon::Settings, "Initialization"), (Icon::Redo, "Reset")],
        "Data" => &[
            (Icon::Picture, "From\nPicture"),
            (Icon::Sheet, "Workbook\nLinks"),
            (Icon::Note, "Convert to\nLinked Data"),
            (Icon::Folder, "Existing\nConnections"),
            (Icon::Folder, "Recent\nSources"),
        ],
        "Review" => {
            &[(Icon::Book, "Thesaurus..."), (Icon::Settings, "Check\nPerformance"), (Icon::Pen, "Hide\nInk"), (Icon::Lock, "Unshare\nWorkbook")]
        }
        "View" => &[
            (Icon::Table, "Split"),
            (Icon::PageLayout, "Reset Window\nPosition"),
            (Icon::Sheet, "Synchronous\nScrolling"),
            (Icon::Book, "Switch\nSheet View"),
            (Icon::Book, "Keep"),
            (Icon::Minus, "Exit"),
            (Icon::Search, "Focus\nCell"),
            (Icon::Sheet, "Navigation"),
        ],
        "Automate" => &[(Icon::Script, "New\nScript"), (Icon::Script, "Office\nScripts"), (Icon::Script, "View\nScripts")],
        "Help" => &[
            (Icon::Comment, "Community"),
            (Icon::Comment, "Contact\nSupport"),
            (Icon::Book, "Excel\nBlog"),
            (Icon::Note, "Feedback"),
            (Icon::Sheet, "Get Excel\nMobile App"),
            (Icon::Book, "Show\nTraining"),
            (Icon::Note, "What's\nNew"),
        ],
        "Table Design" => &[(Icon::Redo, "Refresh")],
        "Format" => &[
            (Icon::Fill, "Shape\nOutline"),
            (Icon::Group, "Group"),
            (Icon::Shapes, "Shape\nEffects"),
            (Icon::Fill, "Text\nFill"),
            (Icon::Pen, "Text\nOutline"),
            (Icon::Settings, "Text\nEffects"),
            (Icon::Fill, "Text\nStyles"),
            (Icon::Note, "Alt\nText"),
        ],
        "Shape Format" => &[
            (Icon::Group, "Group"),
            (Icon::Shapes, "Shape\nEffects"),
            (Icon::Pen, "Edit\nPoints"),
            (Icon::Fill, "Text\nFill"),
            (Icon::Pen, "Text\nOutline"),
            (Icon::Settings, "Text\nEffects"),
            (Icon::Fill, "Text\nStyles"),
            (Icon::Note, "Alt\nText"),
            (Icon::Picture, "Place\nin Cell"),
            (Icon::Picture, "Change\nPicture"),
            (Icon::Picture, "Reset\nPicture"),
            (Icon::Picture, "Compress\nPictures"),
            (Icon::Shapes, "Picture\nBorder"),
            (Icon::Picture, "Picture\nStyles"),
            (Icon::Shapes, "Picture\nEffects"),
            (Icon::Picture, "Artistic\nEffects"),
            (Icon::Picture, "Corrections"),
            (Icon::Picture, "Transparency"),
            (Icon::Picture, "Remove\nBackground"),
        ],
        "Slicer" => &[(Icon::Group, "Group"), (Icon::Table, "Slicer\nStyles"), (Icon::Filter, "Report\nConnections")],
        "PivotTable Analyze" => &[
            (Icon::Filter, "Insert\nSlicer..."),
            (Icon::Filter, "Filter\nConnections"),
            (Icon::Sheet, "Move\nPivotTable"),
            (Icon::Settings, "PivotTable\nName"),
            (Icon::Settings, "PivotField\nName"),
        ],
        "Design" => &[
            (Icon::Table, "Banded\nRows"),
            (Icon::Table, "Banded\nColumns"),
            (Icon::Table, "Blank\nRows"),
            (Icon::Table, "Column\nHeaders"),
            (Icon::Table, "Row\nHeaders"),
        ],
        _ => &[],
    }
}

/// The grey buttons at the end of the open tab, for features still to be built.
pub(super) fn not_built_yet(app: &SheetApp, ui: &mut Ui) {
    let buttons = unbuilt(app.ui.ribbon_tab.as_str());
    if buttons.is_empty() {
        return;
    }
    sep(ui);
    ui.add_enabled_ui(false, |ui| {
        for (icon, label) in buttons {
            big_button(ui, *icon, label, label, false).on_disabled_hover_text(app.ui.language.tr("Not built yet"));
        }
    });
}
