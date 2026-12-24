//! Ribbon buttons for commands that had none on their tab.
//!
//! A button here either does its job or, for a feature the app does not have yet, stays grey and
//! says so: the ribbon shows what is still to be built.

use serde_json::{Value, json};

use super::controls::{act, menu_items, sep, theme_colors};
use super::{Icon, SheetApp, Ui, big_button, big_toggle_button};
use gridcraft_engine::model::{ImageFormat, ObjKind, SLICER_STYLES, ShapeKind, slicer_style_colors, slicer_style_def};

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
    size_menu(app, ui, "Shape\nHeight", "height");
    size_menu(app, ui, "Shape\nWidth", "width");
    let button = big_button(ui, Icon::Settings, "Size and\nProperties", "Size and Properties", true);
    egui::Popup::menu(&button).show(|ui| {
        for (name, w, h) in [("Small", 120, 80), ("Medium", 240, 160), ("Large", 480, 320)] {
            if ui.button(app.ui.language.tr(name)).clicked() {
                ui.close();
                let mut params = object_params(app);
                params["width"] = json!(w);
                params["height"] = json!(h);
                act(app, "object.move", params);
            }
        }
    });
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
    if big_button(ui, Icon::Note, "Office\nClipboard", "Office Clipboard", false).clicked() {
        app.grid.pane = if app.grid.pane.as_deref() == Some("officeClipboard") { None } else { Some("officeClipboard".into()) };
    }
    dialog(app, ui, Icon::Settings, "Format Cell\nAlignment", "formatCells", json!({"tab": "Alignment"}));
    dialog(app, ui, Icon::Settings, "Format Cell\nFont", "formatCells", json!({"tab": "Font"}));
    dialog(app, ui, Icon::Settings, "Format Cell\nNumber", "formatCells", json!({"tab": "Number"}));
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

/// A menu of chart types: name, type, subtype.
fn charts(app: &mut SheetApp, ui: &mut Ui, label: &str, rows: &[(&str, &str, &str)]) {
    let rows: Vec<(&str, &str, Value)> = rows
        .iter()
        .map(|(name, kind, sub)| {
            let params = if sub.is_empty() { json!({"type": kind}) } else { json!({"type": kind, "subtype": sub}) };
            (*name, "insert.chart", params)
        })
        .collect();
    menu(app, ui, Icon::Chart, label, &rows);
}

fn insert_charts(app: &mut SheetApp, ui: &mut Ui) {
    menu(
        app,
        ui,
        Icon::Picture,
        "Illustrations",
        &[("Pictures", "insert.picture", json!({})), ("Shapes", "insert.shape", json!({"kind": "rectangle"})), ("Icons", "insert.icons", json!({}))],
    );
    charts(
        app,
        ui,
        "Insert Column\nor Bar Chart",
        &[
            ("Clustered Column", "column", "clustered"),
            ("Stacked Column", "column", "stacked"),
            ("100% Stacked Column", "column", "stacked100"),
            ("Clustered Bar", "bar", "clustered"),
            ("Stacked Bar", "bar", "stacked"),
            ("100% Stacked Bar", "bar", "stacked100"),
        ],
    );
    charts(
        app,
        ui,
        "Insert Line\nor Area Chart",
        &[
            ("Line", "line", ""),
            ("Line with Markers", "line", "markers"),
            ("Stacked Line", "line", "stacked"),
            ("Area", "area", ""),
            ("Stacked Area", "area", "stacked"),
            ("100% Stacked Area", "area", "stacked100"),
        ],
    );
    charts(app, ui, "Insert Pie or\nDoughnut Chart", &[("Pie", "pie", ""), ("Doughnut", "doughnut", "")]);
    charts(
        app,
        ui,
        "Insert Scatter\nor Bubble Chart",
        &[("Scatter", "scatter", ""), ("Scatter with Straight Lines", "scatter", "markers"), ("Bubble", "bubble", "")],
    );
    charts(app, ui, "Insert\nHierarchy Chart", &[("Treemap", "treemap", ""), ("Sunburst", "sunburst", "")]);
    charts(app, ui, "Insert\nStatistic Chart", &[("Histogram", "histogram", ""), ("Pareto", "pareto", ""), ("Box and Whisker", "boxWhisker", "")]);
    charts(
        app,
        ui,
        "Insert Waterfall,\nFunnel, Stock,\nSurface, or Radar",
        &[("Waterfall", "waterfall", ""), ("Funnel", "funnel", ""), ("Stock", "stock", ""), ("Radar", "radar", "")],
    );
    charts(app, ui, "Insert\nCombo Chart", &[("Combo", "combo", "")]);
    sep(ui);
}

/// The colour of the sparkline in the active cell.
fn sparkline_color(app: &mut SheetApp, ui: &mut Ui, label: &str, colors: &[(&str, &str)]) {
    let rows: Vec<(&str, &str, Value)> =
        colors.iter().map(|(name, color)| (*name, "insert.sparkline", json!({"update": true, "color": color}))).collect();
    menu(app, ui, Icon::Fill, label, &rows);
}

/// Insert: the options of the sparkline in the active cell. Grey when that cell has none.
pub(super) fn insert(app: &mut SheetApp, ui: &mut Ui) {
    super::contextual::pivot_insert_buttons(app, ui);
    insert_charts(app, ui);
    let here = app.session.active().is_some_and(|d| d.wb.active().is_some_and(|s| s.sparklines.iter().any(|x| x.cell == d.selection.active)));
    for (label, kind) in [("Line", "line"), ("Column", "column"), ("Win/Loss", "winLoss")] {
        dialog(app, ui, Icon::Sparkline, label, "sparkline", json!({"type": kind}));
    }
    dialog(app, ui, Icon::Sparkline, "Edit\nData", "sparkline", json!({}));
    ui.add_enabled_ui(here, |ui| {
        menu(
            app,
            ui,
            Icon::Sparkline,
            "Markers",
            &[
                ("Show Markers", "insert.sparkline", json!({"update": true, "markers": true})),
                ("Hide Markers", "insert.sparkline", json!({"update": true, "markers": false})),
            ],
        );
        sparkline_color(
            app,
            ui,
            "Sparkline\nColor",
            &[("Blue", "#5B9BD5"), ("Orange", "#ED7D31"), ("Gray", "#7F7F7F"), ("Gold", "#FFC000"), ("Green", "#70AD47")],
        );
        sparkline_color(
            app,
            ui,
            "Sparkline\nColor Style",
            &[("Dark Blue", "#1F4E79"), ("Dark Red", "#C00000"), ("Dark Green", "#375623"), ("Purple", "#7030A0"), ("Black", "#000000")],
        );
    });
    sparkline_points(app, ui, here);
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

/// Sparkline › Show: each button picks out one kind of point, and shows whether it is on.
fn sparkline_points(app: &mut SheetApp, ui: &mut Ui, here: bool) {
    let points = app
        .session
        .active()
        .and_then(|d| d.wb.active()?.sparklines.iter().find(|x| x.cell == d.selection.active).map(|x| x.points))
        .unwrap_or_default();
    ui.add_enabled_ui(here, |ui| {
        for (label, key, on) in [
            ("High\nPoint", "high", points.high.on),
            ("Low\nPoint", "low", points.low.on),
            ("First\nPoint", "first", points.first.on),
            ("Last\nPoint", "last", points.last.on),
            ("Negative\nPoints", "negative", points.negative.on),
        ] {
            let button = big_button(ui, Icon::Sparkline, label, "Select a cell that has a sparkline first", false);
            if on {
                let edge = egui::Stroke::new(1.5, ui.visuals().selection.stroke.color);
                ui.painter().rect_stroke(button.rect, 3.0, edge, egui::StrokeKind::Inside);
            }
            if button.clicked() {
                act(app, "insert.sparkline", json!({"update": true, key: !on}));
            }
        }
        let rows = [("Red", "#C00000"), ("Orange", "#ED7D31"), ("Green", "#70AD47"), ("Blue", "#1F4E79"), ("Black", "#000000")]
            .map(|(name, color)| (name, "insert.sparkline", json!({"update": true, "markerColor": color})));
        menu(app, ui, Icon::Fill, "Marker\nColor", &rows);
    });
}

pub(super) fn draw(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    go(app, ui, Icon::Pen, "Brush\nPen", "draw.pen", json!({"on": true, "color": "#1F4E79", "width": 4.5}));
    go(app, ui, Icon::Pen, "Fountain\nPen", "draw.pen", json!({"on": true, "color": "#000000", "width": 2.25}));
    go(app, ui, Icon::Pen, "Pencil", "draw.pen", json!({"on": true, "color": "#5B5B5B", "width": 1.25}));
    go(app, ui, Icon::Undo, "Can't\nUndo", "edit.undo", json!({}));
    let can_redo = gridcraft_engine::cmd::can_redo(&app.session).is_ok();
    ui.add_enabled_ui(can_redo, |ui| {
        if big_button(ui, Icon::Redo, "Can't\nRepeat", "Does again the last action you undid", false).clicked() {
            act(app, "edit.redo", json!({}));
        }
    });
    dialog(app, ui, Icon::Search, "Ink\nHelp", "inkHelp", json!({}));
    let has_ink = app
        .session
        .active()
        .and_then(|d| d.wb.active())
        .is_some_and(|sh| sh.shapes.iter().any(|s| s.kind == gridcraft_engine::model::ShapeKind::Ink));
    let can_replay = !app.ui.hide_ink && has_ink;
    let now = ui.input(|i| i.time);
    ui.add_enabled_ui(can_replay, |ui| {
        if big_button(ui, Icon::Pen, "Ink\nReplay", "Plays back the ink strokes on this sheet", false).clicked() {
            let replay = crate::ink_replay::Replay::start(app, now);
            app.ink_replay = replay;
        }
    });
}

pub(super) fn page_layout(app: &mut SheetApp, ui: &mut Ui) {
    menu(
        app,
        ui,
        Icon::PageLayout,
        "Sheet\nOptions",
        &[
            ("Print gridlines", "pageLayout.pageSetup", json!({"gridlines": true})),
            ("Hide print gridlines", "pageLayout.pageSetup", json!({"gridlines": false})),
            ("Print headings", "pageLayout.pageSetup", json!({"headings": true})),
            ("Hide print headings", "pageLayout.pageSetup", json!({"headings": false})),
        ],
    );
}

pub(super) fn data(app: &mut SheetApp, ui: &mut Ui) {
    super::controls::run_button(app, ui, Icon::Filter, "Advanced...", "data.advancedFilter");
    dialog(app, ui, Icon::Folder, "From\nText/CSV", "open", json!({}));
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
    let side_by_side = app.has_side_by_side();
    let on = side_by_side && app.synchronous_scroll_on();
    let sync =
        ui.add_enabled_ui(side_by_side, |ui| big_toggle_button(ui, Icon::Sheet, "Synchronous\nScrolling", "Scroll both windows together", on)).inner;
    let sync = if side_by_side { sync } else { sync.on_disabled_hover_text(app.ui.language.tr("Arrange two windows side by side first")) };
    if sync.clicked() {
        act(app, "view.synchronousScrolling", json!({"on": !on}));
    }
    let reset = ui
        .add_enabled_ui(side_by_side, |ui| {
            big_button(ui, Icon::PageLayout, "Reset Window\nPosition", "Put the two windows in equal halves of the area", false)
        })
        .inner;
    let reset = if side_by_side { reset } else { reset.on_disabled_hover_text(app.ui.language.tr("Arrange two windows side by side first")) };
    if reset.clicked() {
        act(app, "view.arrangeAll", json!({"arrange": "vertical"}));
    }
    dialog(app, ui, Icon::Book, "Custom\nViews...", "customViews", json!({}));
    go(app, ui, Icon::Normal, "New", "file.new", json!({}));
    go(app, ui, Icon::Settings, "Options", "file.options", json!({}));
    if big_button(ui, Icon::Search, "Focus\nCell", "Highlights the row and the column of the selected cell", false).clicked() {
        act(app, "view.focusCell", json!({}));
    }
    let mut on = app.ui.highlight_active_row;
    if ui.checkbox(&mut on, app.ui.language.tr("Focus Row")).on_hover_text(app.ui.language.tr("Highlights the row of the selected cell")).changed() {
        act(app, "options.highlightActiveRow", json!({"on": on}));
    }
    let navigation_open = app.grid.pane.as_deref() == Some("navigation");
    let navigation = big_button(ui, Icon::Sheet, "Navigation", "Navigation pane", false);
    if navigation_open {
        let t = crate::theme::Tokens::get(ui.ctx());
        ui.painter().rect_stroke(navigation.rect, 5.0, egui::Stroke::new(2.0, t.accent), egui::StrokeKind::Inside);
    }
    if navigation.clicked() {
        app.grid.pane = if navigation_open { None } else { Some("navigation".into()) };
    }
}

pub(super) fn review(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    let mut hidden = app.ui.hide_ink;
    if ui
        .checkbox(&mut hidden, app.ui.language.tr("Hide Ink"))
        .on_hover_text(app.ui.language.tr("Leaves out the pen strokes on every sheet"))
        .changed()
    {
        act(app, "review.hideInk", json!({"on": hidden}));
    }
}

pub(super) fn help(app: &mut SheetApp, ui: &mut Ui) {
    dialog(app, ui, Icon::Search, "Help", "commandSearch", json!({}));
    // Questions, problems and wishes go to the project's issue list, and each release says what is new.
    for (icon, label, url) in [
        (Icon::Comment, "Community", "https://discord.gg/artcraft"),
        (Icon::Comment, "Contact\nSupport", "https://github.com/storytold/gridcraft/issues"),
        (Icon::Note, "Feedback", "https://github.com/storytold/gridcraft/issues"),
        (Icon::Note, "What's\nNew", "https://github.com/storytold/gridcraft/releases"),
    ] {
        if big_button(ui, icon, label, url, false).clicked()
            && let Some(open) = &app.services.open_url
        {
            open(url);
        }
    }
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
    slicer_styles(app, ui, id);
    menu(
        app,
        ui,
        Icon::Settings,
        "Slicer\nSettings",
        &[
            ("Slicer Caption", "dialog:slicerCaption", json!({})),
            ("-", "", json!(null)),
            ("1 column", "slicer.set", json!({"slicer": id, "columns": 1})),
            ("2 columns", "slicer.set", json!({"slicer": id, "columns": 2})),
            ("3 columns", "slicer.set", json!({"slicer": id, "columns": 3})),
        ],
    );
    size_menu(app, ui, "Height", "height");
    size_menu(app, ui, "Width", "width");
    size_group(app, ui);
}

/// The built-in slicer styles: each row shows a small swatch of its accent and a plain name.
fn slicer_styles(app: &mut SheetApp, ui: &mut Ui, id: Option<u32>) {
    ui.add_enabled_ui(id.is_some(), |ui| {
        let button = big_button(ui, Icon::Table, "Slicer\nStyles", "Slicer Styles", true);
        egui::Popup::menu(&button).show(|ui| {
            let Some(id) = id else { return };
            let (current_style, theme) = app
                .session
                .active()
                .map(|d| {
                    let style = d.wb.active().and_then(|sh| sh.slicers.iter().find(|s| s.id == id)).map(|s| s.style.clone()).unwrap_or_default();
                    (style, d.wb.theme.clone())
                })
                .unwrap_or_default();
            let selected_style = slicer_style_def(&current_style).map(|d| d.name).unwrap_or("SlicerStyleLight1");
            for def in SLICER_STYLES {
                let selected = def.name == selected_style;
                let sc = slicer_style_colors(def.name, &theme);
                ui.horizontal(|ui| {
                    let (swatch, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                    let swatch_fill = egui::Color32::from_rgb(sc.selected_bg[0], sc.selected_bg[1], sc.selected_bg[2]);
                    let swatch_border = egui::Color32::from_rgb(sc.border[0], sc.border[1], sc.border[2]);
                    ui.painter().rect_filled(swatch, 2.0, swatch_fill);
                    ui.painter().rect_stroke(swatch, 2.0, egui::Stroke::new(1.0, swatch_border), egui::StrokeKind::Inside);
                    let label = app.ui.language.tr(def.label).to_owned();
                    let response = ui.add(egui::Button::selectable(selected, label).frame_when_inactive(false).min_size(egui::vec2(190.0, 20.0)));
                    if selected {
                        let t = crate::theme::Tokens::get(ui.ctx());
                        ui.painter().text(
                            response.rect.right_center() - egui::vec2(8.0, 0.0),
                            egui::Align2::RIGHT_CENTER,
                            "✓",
                            crate::theme::ui_bold(12.0),
                            t.accent,
                        );
                    }
                    if response.clicked() {
                        ui.close();
                        act(app, "slicer.set", json!({"slicer": id, "style": def.name}));
                    }
                });
            }
        });
    });
}

pub(super) fn chart_design(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    chart_styles(app, ui, "Chart\nStyles");
}

fn chart_styles(app: &mut SheetApp, ui: &mut Ui, label: &str) {
    let Some(id) = app.selected_chart() else { return };
    let button = big_button(ui, Icon::Chart, label, label, true);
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
    chart_look_buttons(app, ui);
    chart_styles(app, ui, "Shape\nStyles");
    shapes_gallery(app, ui);
    if big_button(ui, Icon::Settings, "Format\nObject", "Format Chart pane", false).clicked() {
        app.grid.pane = Some("formatChart".into());
    }
    if let Some(id) = app.selected_chart()
        && big_button(ui, Icon::Chart, "Reset to\nMatch Style", "Reset to Match Style", false).clicked()
    {
        act(app, "chart.set", json!({"chart": id, "style": 2}));
    }
}

/// Alt Text, Shape Outline, Shape Effects and the chart text buttons on the Format tab. Every one
/// is grey unless a chart is selected.
fn chart_look_buttons(app: &mut SheetApp, ui: &mut Ui) {
    let id = app.selected_chart();
    ui.add_enabled_ui(id.is_some(), |ui| {
        dialog(app, ui, Icon::Note, "Alt\nText", "altText", json!({}));

        let outline = big_button(ui, Icon::Fill, "Shape\nOutline", "Shape Outline", true);
        if let Some(id) = id {
            egui::Popup::menu(&outline).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                if let Some(color) = crate::widgets::color_palette(ui, &theme_colors(app), "No Outline") {
                    let value = if color == "none" { json!("none") } else { json!(color) };
                    act(app, "chart.set", json!({"chart": id, "outline": value}));
                    ui.close();
                }
                ui.separator();
                for width in [0.75f32, 1.5, 3.0, 6.0] {
                    let label = format!("{width} pt");
                    if ui.button(app.ui.language.tr(&label)).clicked() {
                        act(app, "chart.set", json!({"chart": id, "outlineWidth": width}));
                        ui.close();
                    }
                }
            });
        }

        let effects = big_button(ui, Icon::Shapes, "Shape\nEffects", "Shape Effects", true);
        if let Some(id) = id {
            egui::Popup::menu(&effects).show(|ui| {
                for (label, shadow) in [
                    ("No Shadow", json!(false)),
                    ("Gray Shadow", json!("#808080")),
                    ("Blue Shadow", json!("#5B9BD5")),
                    ("Orange Shadow", json!("#ED7D31")),
                ] {
                    if ui.button(app.ui.language.tr(label)).clicked() {
                        ui.close();
                        act(app, "chart.set", json!({"chart": id, "shadow": shadow}));
                    }
                }
            });
        }

        chart_color_button(app, ui, id, Icon::Fill, "Text\nFill", "Colour of the chart text", "textColor", "Automatic");
        chart_color_button(app, ui, id, Icon::Pen, "Text\nOutline", "Line around the chart text", "textOutline", "No Outline");

        let text_effects = big_button(ui, Icon::Settings, "Text\nEffects", "Shadow behind the chart text", true);
        if let Some(id) = id {
            egui::Popup::menu(&text_effects).show(|ui| {
                for (label, shadow) in [
                    ("No Shadow", json!(false)),
                    ("Gray Shadow", json!("#808080")),
                    ("Blue Shadow", json!("#5B9BD5")),
                    ("Orange Shadow", json!("#ED7D31")),
                ] {
                    if ui.button(app.ui.language.tr(label)).clicked() {
                        ui.close();
                        act(app, "chart.set", json!({"chart": id, "textShadow": shadow}));
                    }
                }
            });
        }

        let styles = big_button(ui, Icon::Fill, "Text\nStyles", "Ready-made looks for the chart text", true);
        if let Some(id) = id {
            egui::Popup::menu(&styles).show(|ui| {
                for (label, color, bold) in [
                    ("Default", json!("none"), false),
                    ("Bold Black", json!("#000000"), true),
                    ("Bold Blue", json!("#5B9BD5"), true),
                    ("Bold Orange", json!("#ED7D31"), true),
                ] {
                    if ui.button(app.ui.language.tr(label)).clicked() {
                        ui.close();
                        let mut params = json!({
                            "chart": id,
                            "textColor": color,
                            "textOutline": false,
                            "textShadow": false,
                            "textBold": bold,
                        });
                        if label == "Default" {
                            params["textSize"] = Value::Null;
                        }
                        act(app, "chart.set", params);
                    }
                }
            });
        }

        if big_button(ui, Icon::Settings, "Format Text\nEffects", "Format Chart pane", false).clicked() {
            app.grid.pane = Some("formatChart".into());
        }
    });
}

fn chart_color_button(app: &mut SheetApp, ui: &mut Ui, id: Option<u32>, icon: Icon, label: &str, tip: &str, key: &str, none_label: &str) {
    let button = big_button(ui, icon, label, tip, true);
    if let Some(id) = id {
        egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            if let Some(color) = crate::widgets::color_palette(ui, &theme_colors(app), none_label) {
                let value = if color == "none" { json!("none") } else { json!(color) };
                let mut params = json!({"chart": id});
                params[key] = value;
                act(app, "chart.set", params);
                ui.close();
            }
        });
    }
}

pub(super) fn shape_format(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    size_group(app, ui);
    shapes_gallery(app, ui);
    let picture = app.selected_object.is_some_and(|o| o.kind == ObjKind::Image);
    ui.add_enabled_ui(picture, |ui| dialog(app, ui, Icon::Note, "Alt\nText", "altText", json!({})));
    picture_tools(app, ui);
    if app.selected_object.is_some_and(|o| o.kind == ObjKind::Shape) {
        shape_styles(app, ui);
        edit_shape(app, ui);
    }
    text_styles(app, ui);
    shape_effects_buttons(app, ui);
}

/// Shape Effects, Format Object and Format Text Effects of the selected shape.
fn shape_effects_buttons(app: &mut SheetApp, ui: &mut Ui) {
    let selected = app.selected_object.filter(|o| o.kind == ObjKind::Shape);
    let kind = selected.and_then(|o| app.session.active().and_then(|d| d.wb.active()?.shapes.iter().find(|s| s.id == o.id).map(|s| s.kind)));
    ui.add_enabled_ui(selected.is_some(), |ui| {
        let button = big_button(ui, Icon::Shapes, "Shape\nEffects", "Shape Effects", true);
        egui::Popup::menu(&button).show(|ui| {
            for (label, shadow) in [
                ("No Shadow", json!(false)),
                ("Gray Shadow", json!("#808080")),
                ("Blue Shadow", json!("#5B9BD5")),
                ("Orange Shadow", json!("#ED7D31")),
            ] {
                if ui.button(app.ui.language.tr(label)).clicked() {
                    ui.close();
                    act(app, "shape.format", json!({"id": selected.map(|o| o.id), "shadow": shadow}));
                }
            }
        });
        if big_button(ui, Icon::Settings, "Format\nObject", "Format Shape pane", false).clicked() {
            app.grid.format_shape_text = false;
            app.grid.pane = Some("formatShape".into());
        }
    });
    ui.add_enabled_ui(kind.is_some_and(can_hold_text), |ui| {
        if big_button(ui, Icon::Settings, "Format Text\nEffects", "Format Shape pane", false).clicked() {
            app.grid.format_shape_text = true;
            app.grid.pane = Some("formatShape".into());
        }
    });
}

fn can_hold_text(kind: ShapeKind) -> bool {
    !matches!(kind, ShapeKind::Line | ShapeKind::Arrow | ShapeKind::Ink | ShapeKind::Icon | ShapeKind::Equation)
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
    dialog(app, ui, Icon::Function, "Fields, Items,\n& Sets", "pivotCalculatedField", json!({}));
    dialog(app, ui, Icon::Sheet, "Move\nPivotTable", "pivotMove", json!({}));
    dialog(app, ui, Icon::Settings, "PivotTable\nName", "pivotName", json!({}));
    dialog(app, ui, Icon::Settings, "PivotField\nName", "pivotValueField", json!({}));
}

/// Places a new shape on the sheet.
fn shapes_gallery(app: &mut SheetApp, ui: &mut Ui) {
    menu(
        app,
        ui,
        Icon::Shapes,
        "Shapes",
        &[
            ("Rectangle", "insert.shape", json!({"kind": "rectangle"})),
            ("Rounded Rectangle", "insert.shape", json!({"kind": "roundedRectangle"})),
            ("Oval", "insert.shape", json!({"kind": "ellipse"})),
            ("Triangle", "insert.shape", json!({"kind": "triangle"})),
            ("Line", "insert.shape", json!({"kind": "line"})),
            ("Arrow", "insert.shape", json!({"kind": "arrow"})),
            ("Text Box", "insert.shape", json!({"kind": "textBox"})),
        ],
    );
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

/// The selected picture: another file in its place, its first size, or moved into its cell.
fn picture_tools(app: &mut SheetApp, ui: &mut Ui) {
    let picture = app.selected_object.filter(|o| o.kind == ObjKind::Image).map(|o| o.id);
    ui.add_enabled_ui(picture.is_some(), |ui| {
        let current = picture.map(|id| picture_format_of(app, id)).unwrap_or_default();
        let rows = |items: &[(&'static str, Value)]| -> Vec<(&'static str, &'static str, Value)> {
            items.iter().map(|(label, value)| (*label, "picture.format", value.clone())).collect()
        };
        let border = big_button(ui, Icon::Shapes, "Picture\nBorder", "Line around the picture", true);
        egui::Popup::menu(&border).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            if let Some(color) = crate::widgets::color_palette(ui, &theme_colors(app), "No Border") {
                if let Some(id) = picture {
                    let border = if color == "none" { Value::Null } else { json!(color) };
                    act(app, "picture.format", json!({"id": id, "borderColor": border}));
                }
                ui.close();
            }
            ui.separator();
            for width in [0.75f32, 1.5, 3.0, 6.0] {
                let label = format!("{width} pt");
                if ui.button(app.ui.language.tr(&label)).clicked() {
                    if let Some(id) = picture {
                        let params = if current.border_color.is_none() {
                            json!({"id": id, "borderColor": "#000000", "borderWidth": width})
                        } else {
                            json!({"id": id, "borderWidth": width})
                        };
                        act(app, "picture.format", params);
                    }
                    ui.close();
                }
            }
        });
        let styles = big_button(ui, Icon::Picture, "Picture\nStyles", "Ready-made looks for the picture", true);
        egui::Popup::menu(&styles).show(|ui| {
            menu_items(
                app,
                ui,
                &rows(&[
                    ("No Style", json!({"id": picture, "borderColor": null, "shadow": false, "rounded": false})),
                    ("Simple Frame", json!({"id": picture, "borderColor": "#000000", "borderWidth": 0.75, "shadow": false, "rounded": false})),
                    ("Thick Black Frame", json!({"id": picture, "borderColor": "#000000", "borderWidth": 3, "shadow": false, "rounded": false})),
                    ("Rounded Corners", json!({"id": picture, "borderColor": null, "borderWidth": 0.75, "shadow": false, "rounded": true})),
                    ("Drop Shadow", json!({"id": picture, "borderColor": null, "borderWidth": 0.75, "shadow": true, "rounded": false})),
                ]),
            );
        });
        let effects = big_button(ui, Icon::Shapes, "Picture\nEffects", "Shadow and rounded corners", true);
        egui::Popup::menu(&effects).show(|ui| {
            menu_items(
                app,
                ui,
                &rows(&[
                    ("Shadow On", json!({"id": picture, "shadow": true})),
                    ("Shadow Off", json!({"id": picture, "shadow": false})),
                    ("Rounded Corners On", json!({"id": picture, "rounded": true})),
                    ("Rounded Corners Off", json!({"id": picture, "rounded": false})),
                ]),
            );
        });
        let corrections = big_button(ui, Icon::Picture, "Corrections", "Brightness and contrast", true);
        egui::Popup::menu(&corrections).show(|ui| {
            menu_items(
                app,
                ui,
                &rows(&[
                    ("Brightness +20%", json!({"id": picture, "brightness": 20})),
                    ("Brightness -20%", json!({"id": picture, "brightness": -20})),
                    ("Contrast +20%", json!({"id": picture, "contrast": 20})),
                    ("Contrast -20%", json!({"id": picture, "contrast": -20})),
                    ("Reset Corrections", json!({"id": picture, "brightness": 0, "contrast": 0})),
                ]),
            );
        });
        let transparency = big_button(ui, Icon::Picture, "Transparency", "See through the picture", true);
        egui::Popup::menu(&transparency).show(|ui| {
            let values: Vec<(&str, String)> = [0u8, 15, 30, 50, 65, 80, 95].into_iter().map(|p| ("", format!("{p}%"))).collect();
            let options: Vec<Value> = [0u8, 15, 30, 50, 65, 80, 95].into_iter().map(|p| json!({"id": picture, "transparency": p})).collect();
            let items: Vec<(&str, &str, Value)> =
                values.iter().zip(options).map(|((_, label), value)| (label.as_str(), "picture.format", value)).collect();
            menu_items(app, ui, &items);
        });
        let artistic = big_button(ui, Icon::Picture, "Artistic\nEffects", "Black and white photo", true);
        egui::Popup::menu(&artistic).show(|ui| {
            menu_items(
                app,
                ui,
                &rows(&[("None", json!({"id": picture, "grayscale": false})), ("Black and White Photo", json!({"id": picture, "grayscale": true}))]),
            );
        });
        dialog(app, ui, Icon::Picture, "Change\nPicture", "insertPicture", json!({"replace": picture}));
        if big_button(ui, Icon::Picture, "Reset\nPicture", "Gives the picture its first size again", false).clicked() {
            act(app, "picture.reset", json!({"id": picture}));
        }
        if big_button(ui, Icon::Picture, "Place\nin Cell", "Moves the picture into the cell under its corner", false).clicked() {
            act(app, "picture.placeInCell", json!({"id": picture}));
            app.clear_object_selection();
        }
    });
}

fn picture_format_of(app: &SheetApp, id: u32) -> ImageFormat {
    app.session
        .active()
        .and_then(|d| d.wb.active())
        .and_then(|sh| sh.images.iter().find(|image| image.id == id))
        .map(|image| image.format.clone())
        .unwrap_or_default()
}

/// Text Fill, Text Outline, Text Effects and Text Styles of the selected shape's words.
fn text_styles(app: &mut SheetApp, ui: &mut Ui) {
    let id = app.selected_object.filter(|o| o.kind == ObjKind::Shape).map(|o| o.id);
    let kind = app.session.active().and_then(|d| d.wb.active()?.shapes.iter().find(|s| Some(s.id) == id).map(|s| s.kind));
    let has_text = kind.is_some_and(can_hold_text);
    ui.add_enabled_ui(has_text, |ui| {
        for (label, key, tip) in [("Text\nFill", "fill", "Colour of the words"), ("Text\nOutline", "outline", "Line around the letters")] {
            let button = big_button(ui, if key == "fill" { Icon::Fill } else { Icon::Pen }, label, tip, true);
            egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                if let Some(color) = crate::widgets::color_palette(ui, &super::controls::theme_colors(app), "Automatic") {
                    let mut params = json!({"id": id});
                    params[key] = match (color.as_str(), key) {
                        ("none", "outline") => json!(false),
                        ("none", _) => json!("#000000"),
                        (color, _) => json!(color),
                    };
                    act(app, "wordArt.set", params);
                    ui.close();
                }
            });
        }
        let button = big_button(ui, Icon::Settings, "Text\nEffects", "Shadow behind the letters", true);
        egui::Popup::menu(&button).show(|ui| {
            for (label, shadow) in [
                ("No Shadow", json!(false)),
                ("Gray Shadow", json!("#808080")),
                ("Blue Shadow", json!("#5B9BD5")),
                ("Orange Shadow", json!("#ED7D31")),
            ] {
                if ui.button(app.ui.language.tr(label)).clicked() {
                    act(app, "wordArt.set", json!({"id": id, "shadow": shadow}));
                    ui.close();
                }
            }
        });
        let button = big_button(ui, Icon::Fill, "Text\nStyles", "Ready-made looks for the words", true);
        egui::Popup::menu(&button).show(|ui| {
            for style in &gridcraft_engine::cmd::wordart::STYLES {
                if ui.button(style.name).clicked() {
                    act(app, "wordArt.set", json!({"id": id, "style": style.name}));
                    ui.close();
                }
            }
        });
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
        "Home" => &[(Icon::Plus, "Add-ins")],
        "Insert" => &[(Icon::Checkbox, "Forms")],
        "Draw" => &[(Icon::Pen, "Action\nPen"), (Icon::Function, "Ink to\nMath")],
        "Page Layout" => &[(Icon::Theme, "Effects"), (Icon::Group, "Group")],
        "Formulas" => &[(Icon::Function, "Insert\nPython"), (Icon::Script, "Editor"), (Icon::Settings, "Initialization"), (Icon::Redo, "Reset")],
        "Data" => &[(Icon::Picture, "From\nPicture"), (Icon::Sheet, "Workbook\nLinks"), (Icon::Note, "Convert to\nLinked Data")],
        "Review" => &[(Icon::Book, "Thesaurus..."), (Icon::Lock, "Unshare\nWorkbook")],
        "View" => &[(Icon::Book, "Switch\nSheet View"), (Icon::Book, "Keep"), (Icon::Minus, "Exit")],
        "Automate" => &[(Icon::Script, "New\nScript"), (Icon::Script, "Office\nScripts"), (Icon::Script, "View\nScripts")],
        "Help" => &[(Icon::Book, "Excel\nBlog"), (Icon::Sheet, "Get Excel\nMobile App"), (Icon::Book, "Show\nTraining")],
        "Format" => &[(Icon::Group, "Group")],
        "Shape Format" => {
            &[(Icon::Group, "Group"), (Icon::Pen, "Edit\nPoints"), (Icon::Picture, "Compress\nPictures"), (Icon::Picture, "Remove\nBackground")]
        }
        "Slicer" => &[(Icon::Group, "Group"), (Icon::Filter, "Report\nConnections")],
        "PivotTable Analyze" => &[(Icon::Filter, "Insert\nSlicer..."), (Icon::Filter, "Filter\nConnections")],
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
