//! Ribbon buttons from the missing-button plan that were not on a tab yet.
//!
//! Left out on purpose: Maps, Timeline, Analyze Data, From Web, Show Changes, Translate,
//! Relationships, Insert Timeline, Data Model, table Export / Open in Browser / Unlink,
//! Picture Layout, Data Type Icons, and OLAP Tools.

use serde_json::{Value, json};

use super::controls::{act, menu_items, sep};
use super::{Icon, SheetApp, Ui, big_button, vec2};
use crate::{Notice, NoticeKind};

fn say(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, text: &str) {
    if big_button(ui, icon, label, text, false).clicked() {
        app.notice = Some(Notice { text: text.into(), kind: NoticeKind::Info, action: None });
    }
}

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

fn notice(app: &mut SheetApp, text: &str) {
    app.notice = Some(Notice { text: text.into(), kind: NoticeKind::Info, action: None });
}

pub(super) fn home(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    dialog(app, ui, Icon::Settings, "Format Cell\nAlignment", "formatCells", json!({"tab": "Alignment"}));
    dialog(app, ui, Icon::Settings, "Format Cell\nFont", "formatCells", json!({"tab": "Font"}));
    dialog(app, ui, Icon::Settings, "Format Cell\nNumber", "formatCells", json!({"tab": "Number"}));
    say(app, ui, Icon::Note, "Office\nClipboard", "This app keeps one clipboard item. A multi-item Office Clipboard is not in the app.");
}

pub(super) fn insert(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    menu(
        app,
        ui,
        Icon::Picture,
        "Illustrations",
        &[
            ("Pictures", "insert.picture", json!({})),
            ("Shapes", "insert.shape", json!({"kind": "rectangle"})),
            ("Icons", "insert.icons", json!({})),
        ],
    );
    say(app, ui, Icon::Note, "Forms", "Form controls under this name are not in the app.");
    charts(app, ui, "Insert Column\nor Bar Chart", &[
        ("Clustered Column", "column", "clustered"),
        ("Stacked Column", "column", "stacked"),
        ("100% Stacked Column", "column", "stacked100"),
        ("Clustered Bar", "bar", "clustered"),
        ("Stacked Bar", "bar", "stacked"),
        ("100% Stacked Bar", "bar", "stacked100"),
    ]);
    charts(app, ui, "Insert Line\nor Area Chart", &[
        ("Line", "line", ""),
        ("Line with Markers", "line", "markers"),
        ("Stacked Line", "line", "stacked"),
        ("Area", "area", ""),
        ("Stacked Area", "area", "stacked"),
        ("100% Stacked Area", "area", "stacked100"),
    ]);
    charts(app, ui, "Insert Pie or\nDoughnut Chart", &[("Pie", "pie", ""), ("Doughnut", "doughnut", "")]);
    charts(app, ui, "Insert Scatter\nor Bubble Chart", &[
        ("Scatter", "scatter", ""),
        ("Scatter with Straight Lines", "scatter", "markers"),
        ("Bubble", "bubble", ""),
    ]);
    charts(app, ui, "Insert\nHierarchy Chart", &[("Treemap", "treemap", ""), ("Sunburst", "sunburst", "")]);
    charts(app, ui, "Insert\nStatistic Chart", &[
        ("Histogram", "histogram", ""),
        ("Pareto", "pareto", ""),
        ("Box and Whisker", "boxWhisker", ""),
    ]);
    charts(app, ui, "Insert Waterfall,\nFunnel, Stock,\nSurface, or Radar", &[
        ("Waterfall", "waterfall", ""),
        ("Funnel", "funnel", ""),
        ("Stock", "stock", ""),
        ("Surface", "", ""),
        ("Radar", "radar", ""),
    ]);
    charts(app, ui, "Insert\nCombo Chart", &[("Combo", "combo", "")]);
    sep(ui);
    dialog(app, ui, Icon::Sparkline, "Line", "sparkline", json!({"type": "line"}));
    dialog(app, ui, Icon::Sparkline, "Column", "sparkline", json!({"type": "column"}));
    dialog(app, ui, Icon::Sparkline, "Win/Loss", "sparkline", json!({"type": "winLoss"}));
    go(app, ui, Icon::Sparkline, "Markers", "insert.sparkline", json!({"update": true, "markers": true}));
    dialog(app, ui, Icon::Sparkline, "Edit\nData", "sparkline", json!({}));
    color_menu(app, ui, "Sparkline\nColor");
    color_menu(app, ui, "Marker\nColor");
    color_menu(app, ui, "Sparkline\nColor Style");
    for label in ["First\nPoint", "Last\nPoint", "High\nPoint", "Low\nPoint", "Negative\nPoints"] {
        say(app, ui, Icon::Sparkline, label, "This sparkline stores one color for the series. Separate point colors are not stored.");
    }
}

fn charts(app: &mut SheetApp, ui: &mut Ui, label: &str, rows: &[(&str, &str, &str)]) {
    let button = big_button(ui, Icon::Chart, label, label, true);
    egui::Popup::menu(&button).show(|ui| {
        for (name, kind, sub) in rows {
            let response = ui.add(egui::Button::new(app.ui.language.tr(name)).frame_when_inactive(false).min_size(vec2(220.0, 22.0)));
            if response.clicked() {
                ui.close();
                if kind.is_empty() {
                    notice(app, "A surface chart is not a chart type in this app.");
                } else {
                    let mut params = json!({"type": kind});
                    if !sub.is_empty() {
                        params["subtype"] = json!(sub);
                    }
                    act(app, "insert.chart", params);
                }
            }
        }
    });
}

fn color_menu(app: &mut SheetApp, ui: &mut Ui, label: &str) {
    let button = big_button(ui, Icon::Fill, label, label, true);
    let colors = [("Blue", "#5B9BD5"), ("Orange", "#ED7D31"), ("Gray", "#7F7F7F"), ("Gold", "#FFC000"), ("Green", "#70AD47")];
    egui::Popup::menu(&button).show(|ui| {
        for (name, hex) in colors {
            if ui.button(name).clicked() {
                ui.close();
                act(app, "insert.sparkline", json!({"update": true, "color": hex}));
            }
        }
    });
}

pub(super) fn draw(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    go(app, ui, Icon::Pen, "Brush\nPen", "draw.pen", json!({"on": true, "color": "#1F4E79", "width": 4.5}));
    go(app, ui, Icon::Pen, "Fountain\nPen", "draw.pen", json!({"on": true, "color": "#000000", "width": 2.25}));
    go(app, ui, Icon::Pen, "Pencil", "draw.pen", json!({"on": true, "color": "#5B5B5B", "width": 1.25}));
    say(app, ui, Icon::Pen, "Action\nPen", "An ink gesture that runs an action is not in this app.");
    say(app, ui, Icon::Redo, "Can't\nRepeat", "Nothing to repeat.");
    go(app, ui, Icon::Undo, "Can't\nUndo", "edit.undo", json!({}));
    dialog(app, ui, Icon::Search, "Ink\nHelp", "commandSearch", json!({}));
    say(app, ui, Icon::Pen, "Ink\nReplay", "Playing ink strokes back is not in this app.");
    say(app, ui, Icon::Function, "Ink to\nMath", "Handwriting math recognition is not in this app.");
}

pub(super) fn page_layout(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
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

pub(super) fn formulas(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    let python = "Python cells are not in this app.";
    say(app, ui, Icon::Function, "Insert\nPython", python);
    say(app, ui, Icon::Script, "Editor", python);
    say(app, ui, Icon::Settings, "Initialization", python);
    say(app, ui, Icon::Redo, "Reset", python);
}

pub(super) fn data(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    say(app, ui, Icon::Picture, "From\nPicture", "Turning a picture of a table into cells is not in this app.");
    go(app, ui, Icon::Sheet, "Workbook\nLinks", "data.queriesConnections", json!({}));
    say(app, ui, Icon::Note, "Convert to\nLinked Data", "Linked data types are not in this app.");
    say(app, ui, Icon::Folder, "Existing\nConnections", "Online connection lists are not in this app.");
    say(app, ui, Icon::Folder, "Recent\nSources", "Recent online sources are not in this app.");
}

pub(super) fn review(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    go(app, ui, Icon::Settings, "Check\nPerformance", "review.workbookStatistics", json!({}));
    say(app, ui, Icon::Pen, "Hide\nInk", "Hiding ink on the sheet is not a switch in this app.");
    say(app, ui, Icon::Lock, "Unshare\nWorkbook", "Sharing a workbook with other people is not in this app.");
}

pub(super) fn view(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    say(app, ui, Icon::PageLayout, "Reset Window\nPosition", "Placing the window frame is not a command in this app.");
    say(app, ui, Icon::Sheet, "Synchronous\nScrolling", "Two windows do not scroll together in this app.");
    if big_button(ui, Icon::Sheet, "View Side\nby Side", "Opens another window on this workbook. Scrolling is not linked.", false).clicked() {
        act(app, "view.newWindow", json!({}));
        notice(app, "Another window opens on this workbook. The windows do not scroll together.");
    }
    go(app, ui, Icon::Book, "Switch\nSheet View", "view.customViews", json!({"show": "Sheet View"}));
    if big_button(ui, Icon::Book, "Keep", "Saves a local view of this sheet, the selection, the zoom, and frozen panes.", false).clicked() {
        act(app, "view.customViews", json!({"save": "Sheet View"}));
        notice(app, "Custom views stay in this workbook. They keep the sheet, selection, zoom, and frozen panes.");
    }
    go(app, ui, Icon::Minus, "Exit", "view.customViews", json!({"delete": "Sheet View"}));
    say(app, ui, Icon::Search, "Focus\nCell", "Highlighting the active cell's row and column is not drawn in this app.");
    say(app, ui, Icon::Sheet, "Navigation", "The sheet tabs are the navigation. A separate navigation pane is not in this app.");
}

pub(super) fn automate(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    let scripts = "Office Scripts are a cloud service and are not in this app.";
    say(app, ui, Icon::Script, "Office\nScripts", scripts);
    say(app, ui, Icon::Script, "View\nScripts", scripts);
}

pub(super) fn help(app: &mut SheetApp, ui: &mut Ui) {
    dialog(app, ui, Icon::Search, "Help", "commandSearch", json!({}));
    say(app, ui, Icon::Comment, "Community", "A community forum is not in this app.");
    say(app, ui, Icon::Comment, "Contact\nSupport", "Contacting support is not in this app.");
    say(app, ui, Icon::Book, "Excel\nBlog", "The Excel blog is not in this app.");
    say(app, ui, Icon::Note, "Feedback", "Sending feedback is not in this app.");
    say(app, ui, Icon::Sheet, "Get Excel\nMobile App", "The Excel mobile app is not in this app.");
    say(app, ui, Icon::Book, "Show\nTraining", "Training lessons are not in this app.");
    say(app, ui, Icon::Note, "What's\nNew", "A what's-new list is not in this app.");
}

pub(super) fn slicer(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    say(app, ui, Icon::Table, "Slicer\nStyles", "Slicer styles are not stored.");
    say(app, ui, Icon::Settings, "Slicer\nCaption", "The caption stays the column name. A caption box is not on this ribbon.");
    menu(
        app,
        ui,
        Icon::Table,
        "Columns",
        &[
            ("1 column", "slicer.set", json!({"columns": 1})),
            ("2 columns", "slicer.set", json!({"columns": 2})),
            ("3 columns", "slicer.set", json!({"columns": 3})),
        ],
    );
    size_menu(app, ui, "Height", "height", "slicer.set");
    size_menu(app, ui, "Width", "width", "slicer.set");
    size_menu(app, ui, "Shape\nHeight", "height", "slicer.set");
    size_menu(app, ui, "Shape\nWidth", "width", "slicer.set");
    menu(
        app,
        ui,
        Icon::Settings,
        "Size and\nProperties",
        &[
            ("Small", "slicer.set", json!({"width": 120, "height": 140})),
            ("Medium", "slicer.set", json!({"width": 180, "height": 200})),
            ("Large", "slicer.set", json!({"width": 240, "height": 280})),
        ],
    );
    menu(
        app,
        ui,
        Icon::Settings,
        "Slicer\nSettings",
        &[
            ("1 column", "slicer.set", json!({"columns": 1})),
            ("2 columns", "slicer.set", json!({"columns": 2})),
            ("3 columns", "slicer.set", json!({"columns": 3})),
        ],
    );
    say(app, ui, Icon::Filter, "Report\nConnections", "A slicer filters one table. Choosing more tables is not in this app.");
}

pub(super) fn chart_design(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    let button = big_button(ui, Icon::Chart, "Chart\nStyles", "Chart Styles", true);
    egui::Popup::menu(&button).show(|ui| {
        for n in 1u32..=8 {
            if ui.button(format!("Style {n}")).clicked() {
                ui.close();
                let mut params = chart_params(app);
                params["style"] = json!(n);
                act(app, "chart.set", params);
            }
        }
    });
}

pub(super) fn format_chart(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    size_menu(app, ui, "Shape\nHeight", "height", "chart.set");
    size_menu(app, ui, "Shape\nWidth", "width", "chart.set");
    chart_size(app, ui);
    chart_styles(app, ui, "Shape\nStyles");
    say(app, ui, Icon::Shapes, "Shape\nEffects", "Shadow, glow, and soft edges are not stored on the chart.");
    shapes_gallery(app, ui);
    word_art(app, ui);
    say(app, ui, Icon::Note, "Alt\nText", "Alt text is stored when a picture is inserted. Editing it on the selection is not a separate command.");
    if big_button(ui, Icon::Chart, "Reset to\nMatch Style", "Reset to Match Style", false).clicked() {
        let mut params = chart_params(app);
        params["style"] = json!(2);
        act(app, "chart.set", params);
    }
    go(app, ui, Icon::Settings, "Format\nObject", "chart.formatSelection", chart_params(app));
}

pub(super) fn shape_format(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    object_size(app, ui, "Shape\nHeight", "height");
    object_size(app, ui, "Shape\nWidth", "width");
    object_box(app, ui);
    shape_styles(app, ui);
    say(app, ui, Icon::Shapes, "Shape\nEffects", "Shadow, glow, and soft edges are not stored on the shape.");
    shapes_gallery(app, ui);
    edit_shape(app, ui);
    say(app, ui, Icon::Pen, "Edit\nPoints", "Editing a shape's points is not in this app.");
    word_art(app, ui);
    dialog(app, ui, Icon::Settings, "Format\nObject", "formatCells", json!({"tab": "Font"}));
    say(app, ui, Icon::Note, "Alt\nText", "Alt text is stored when a picture is inserted. Editing it on the selection is not a separate command.");
    sep(ui);
    go(app, ui, Icon::Picture, "Place\nin Cell", "insert.picture", json!({"placement": "cell"}));
    say(app, ui, Icon::Picture, "Change\nPicture", "Replacing the selected picture is not a separate command. Insert places a new picture.");
    say(app, ui, Icon::Picture, "Reset\nPicture", "Restoring a picture's original size is not a separate command.");
    say(app, ui, Icon::Picture, "Compress\nPictures", "Recompressing a stored picture is not in this app.");
    say(app, ui, Icon::Shapes, "Picture\nBorder", "A line around a picture is not stored.");
    say(app, ui, Icon::Picture, "Picture\nStyles", "Picture style presets are not stored.");
    say(app, ui, Icon::Shapes, "Picture\nEffects", "Picture effects are not stored.");
    say(app, ui, Icon::Picture, "Artistic\nEffects", "Artistic effects are not stored.");
    say(app, ui, Icon::Picture, "Corrections", "Brightness and contrast are not stored on a picture.");
    say(app, ui, Icon::Picture, "Transparency", "Picture transparency is not stored.");
    say(app, ui, Icon::Picture, "Remove\nBackground", "Removing a picture background is not in this app.");
}

pub(super) fn pivot_analyze(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    go(app, ui, Icon::Plus, "Expand\nField", "pivot.collapse", json!({"collapse": false}));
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
    go(app, ui, Icon::Function, "Fields, Items,\n& Sets", "pivot.calculatedField", json!({}));
    say(app, ui, Icon::Filter, "Filter\nConnections", "Choosing which slicers filter this pivot is not in this app.");
    say(app, ui, Icon::Sheet, "Move\nPivotTable", "Moving a pivot to another cell is not a separate command.");
    say(app, ui, Icon::Settings, "PivotTable\nName", "Renaming the pivot is not a separate command. Field Settings changes a value field.");
    say(app, ui, Icon::Settings, "PivotField\nName", "Renaming a field is not a separate command. Field Settings changes a value field.");
}

pub(super) fn pivot_design(app: &mut SheetApp, ui: &mut Ui) {
    sep(ui);
    say(app, ui, Icon::Table, "Blank\nRows", "Blank rows between groups are not a separate switch in this app.");
    menu(
        app,
        ui,
        Icon::Table,
        "Column\nHeaders",
        &[
            ("Show headers", "pivot.layout", json!({"showHeaders": true})),
            ("Hide headers", "pivot.layout", json!({"showHeaders": false})),
        ],
    );
    menu(
        app,
        ui,
        Icon::Table,
        "Row\nHeaders",
        &[
            ("Show headers", "pivot.layout", json!({"showHeaders": true})),
            ("Hide headers", "pivot.layout", json!({"showHeaders": false})),
        ],
    );
}

fn size_menu(app: &mut SheetApp, ui: &mut Ui, label: &str, key: &str, id: &str) {
    let button = big_button(ui, Icon::PageLayout, label, label, true);
    egui::Popup::menu(&button).show(|ui| {
        for n in [80.0, 120.0, 180.0, 240.0] {
            if ui.button(format!("{n:.0} pt")).clicked() {
                ui.close();
                let mut params = if id == "chart.set" { chart_params(app) } else { json!({}) };
                params[key] = json!(n);
                act(app, id, params);
            }
        }
    });
}

fn chart_size(app: &mut SheetApp, ui: &mut Ui) {
    let button = big_button(ui, Icon::Settings, "Size and\nProperties", "Size and Properties", true);
    egui::Popup::menu(&button).show(|ui| {
        for (name, w, h) in [("Small", 240.0, 160.0), ("Medium", 360.0, 240.0), ("Large", 480.0, 320.0)] {
            if ui.button(name).clicked() {
                ui.close();
                let mut params = chart_params(app);
                params["width"] = json!(w);
                params["height"] = json!(h);
                act(app, "chart.set", params);
            }
        }
    });
}

fn chart_styles(app: &mut SheetApp, ui: &mut Ui, label: &str) {
    let button = big_button(ui, Icon::Shapes, label, label, true);
    egui::Popup::menu(&button).show(|ui| {
        for n in 1u32..=8 {
            if ui.button(format!("Style {n}")).clicked() {
                ui.close();
                let mut params = chart_params(app);
                params["style"] = json!(n);
                act(app, "chart.set", params);
            }
        }
    });
}

fn chart_params(app: &SheetApp) -> Value {
    match app.selected_chart() {
        Some(id) => json!({"chart": id}),
        None => json!({}),
    }
}

fn object_size(app: &mut SheetApp, ui: &mut Ui, label: &str, key: &str) {
    let button = big_button(ui, Icon::PageLayout, label, label, true);
    egui::Popup::menu(&button).show(|ui| {
        for n in [80.0, 120.0, 180.0, 240.0] {
            if ui.button(format!("{n:.0} pt")).clicked() {
                ui.close();
                let mut params = object_params(app);
                params[key] = json!(n);
                act(app, "object.move", params);
            }
        }
    });
}

fn object_box(app: &mut SheetApp, ui: &mut Ui) {
    let button = big_button(ui, Icon::Settings, "Size and\nProperties", "Size and Properties", true);
    egui::Popup::menu(&button).show(|ui| {
        for (name, w, h) in [("Small", 80.0, 60.0), ("Medium", 140.0, 100.0), ("Large", 220.0, 160.0)] {
            if ui.button(name).clicked() {
                ui.close();
                let mut params = object_params(app);
                params["width"] = json!(w);
                params["height"] = json!(h);
                act(app, "object.move", params);
            }
        }
    });
}

fn object_params(app: &SheetApp) -> Value {
    match app.selected_object {
        Some(object) => json!({"kind": object.kind.name(), "id": object.id}),
        None => json!({}),
    }
}

fn shape_styles(app: &mut SheetApp, ui: &mut Ui) {
    let button = big_button(ui, Icon::Shapes, "Shape\nStyles", "Shape Styles", true);
    let rows = [("Blue", "#5B9BD5", "#2F5496"), ("Orange", "#ED7D31", "#C65911"), ("Green", "#70AD47", "#548235"), ("Gray", "#7F7F7F", "#595959")];
    egui::Popup::menu(&button).show(|ui| {
        for (name, fill, line) in rows {
            if ui.button(name).clicked() {
                ui.close();
                let mut params = object_params(app);
                params["color"] = json!(fill);
                act(app, "chart.shapeFill", params);
                let mut line_params = object_params(app);
                line_params["color"] = json!(line);
                act(app, "chart.shapeOutline", line_params);
            }
        }
    });
}

fn shapes_gallery(app: &mut SheetApp, ui: &mut Ui) {
    menu(
        app,
        ui,
        Icon::Shapes,
        "Shapes",
        &[
            ("Rectangle", "insert.shape", json!({"kind": "rectangle"})),
            ("Rounded rectangle", "insert.shape", json!({"kind": "roundedRectangle"})),
            ("Ellipse", "insert.shape", json!({"kind": "ellipse"})),
            ("Triangle", "insert.shape", json!({"kind": "triangle"})),
            ("Line", "insert.shape", json!({"kind": "line"})),
            ("Arrow", "insert.shape", json!({"kind": "arrow"})),
            ("Text box", "insert.shape", json!({"kind": "textBox"})),
        ],
    );
}

fn edit_shape(app: &mut SheetApp, ui: &mut Ui) {
    menu(
        app,
        ui,
        Icon::Shapes,
        "Edit\nShape",
        &[
            ("Rectangle", "insert.shape", json!({"kind": "rectangle"})),
            ("Ellipse", "insert.shape", json!({"kind": "ellipse"})),
            ("Triangle", "insert.shape", json!({"kind": "triangle"})),
            ("Arrow", "insert.shape", json!({"kind": "arrow"})),
        ],
    );
}

fn word_art(app: &mut SheetApp, ui: &mut Ui) {
    let fill = big_button(ui, Icon::Fill, "Text\nFill", "Text Fill", true);
    let colors = [("Blue", "#5B9BD5"), ("Black", "#000000"), ("White", "#FFFFFF"), ("Orange", "#ED7D31"), ("Green", "#70AD47")];
    egui::Popup::menu(&fill).show(|ui| {
        for (name, hex) in colors {
            if ui.button(name).clicked() {
                ui.close();
                act(app, "home.fontColor", json!({"color": hex}));
            }
        }
    });
    say(app, ui, Icon::Pen, "Text\nOutline", "A text outline is not stored on this object.");
    menu(
        app,
        ui,
        Icon::Settings,
        "Text\nEffects",
        &[("Bold", "home.bold", json!({"on": true})), ("Italic", "home.italic", json!({"on": true}))],
    );
    dialog(app, ui, Icon::Settings, "Format Text\nEffects", "formatCells", json!({"tab": "Font"}));
    let styles = big_button(ui, Icon::Fill, "Text\nStyles", "Text Styles", true);
    egui::Popup::menu(&styles).show(|ui| {
        for (name, hex) in colors {
            if ui.button(name).clicked() {
                ui.close();
                act(app, "home.fontColor", json!({"color": hex}));
            }
        }
    });
}
