use super::controls::{act, anchor_keytip, control_keytip, keytip, menu_items, run_button, sep};
use super::galleries::{paint_table_swatch, table_gallery};
use super::missing::object_params;
use super::{Color32, Icon, Sense, SheetApp, Stroke, StrokeKind, Tokens, Ui, big_button, big_split_button, icon_button, json, keytip_table, vec2};

/// Draws the Table Design tab: rename, resize, remove duplicates, convert to range, slicer, table options and the style strip.
pub(super) fn table_design(app: &mut SheetApp, ui: &mut Ui) {
    let Some((tname, header, totals, banded, banded_c, first, last, filter, style, has_source)) = app.session.active().and_then(|d| {
        let sh = d.wb.active()?;
        let t = sh.table_at(d.selection.active)?;
        Some((
            t.name.clone(),
            t.header_row,
            t.totals_row,
            t.banded_rows,
            t.banded_cols,
            t.first_col,
            t.last_col,
            t.filter_button,
            t.style.clone(),
            t.source_path.is_some(),
        ))
    }) else {
        return;
    };
    ui.vertical(|ui| {
        ui.label(egui::RichText::new("Table Name:").small());
        let field = egui::Id::unique(("gridcraft.table_name", &tname));
        if let Some(name) = crate::widgets::committed_text(ui, field, &tname, Some(120.0))
            && name != tname
        {
            act(app, "table.rename", json!({"table": tname, "name": name}));
        }
        ui.ctx().accesskit_node_builder(field, |node| node.set_label(app.ui.language.tr("Table Name")));
    });
    let __k = big_button(ui, Icon::Table, "Resize\nTable", "Resize Table", false);
    control_keytip(app, ui, &__k, "dialog:tableResize");
    if __k.clicked() {
        app.open_dialog("tableResize", json!({}));
    }
    sep(ui);
    let __k = big_button(ui, Icon::Duplicates, "Remove\nDuplicates", "Remove Duplicates", false);
    control_keytip(app, ui, &__k, "data.removeDuplicates");
    if __k.clicked() {
        act(app, "data.removeDuplicates", json!({}));
    }
    let refresh_tip = if has_source { "Reads the source file again and updates the table" } else { "This table has no source file to refresh" };
    let refresh = ui.add_enabled_ui(has_source, |ui| big_button(ui, Icon::Redo, "Refresh", refresh_tip, false)).inner;
    let refresh = if has_source { refresh } else { refresh.on_disabled_hover_text(app.ui.language.tr(refresh_tip)) };
    if refresh.clicked() {
        act(app, "table.refresh", json!({}));
    }
    let __k = big_button(ui, Icon::Table, "Convert\nto Range", "Convert to Range", false);
    control_keytip(app, ui, &__k, "table.convertToRange");
    if __k.clicked() {
        act(app, "table.convertToRange", json!({"table": tname}));
    }
    sep(ui);
    if big_button(ui, Icon::Filter, "Insert\nSlicer", "Insert Slicer", false).clicked() {
        act(app, "table.insertSlicer", json!({"table": tname}));
    }
    if big_button(ui, Icon::Settings, "Properties", "Workbook Properties", false).clicked() {
        app.open_dialog("workbookProperties", json!({}));
    }
    run_button(app, ui, Icon::PivotTable, "Summarize with\nPivotTable", "table.summarizePivot");
    sep(ui);
    ui.vertical(|ui| {
        for (label, cmd, v) in [
            ("Header Row", "table.headerRow", header && filter),
            ("Total Row", "table.totalRow", totals),
            ("Banded Rows", "table.bandedRows", banded),
        ] {
            let mut on = v;
            if ui.checkbox(&mut on, label).changed() {
                act(app, cmd, json!({"table": tname, "on": on}));
            }
        }
    });
    ui.vertical(|ui| {
        for (label, cmd, v) in [
            ("First Column", "table.firstColumn", first),
            ("Last Column", "table.lastColumn", last),
            ("Banded Columns", "table.bandedColumns", banded_c),
        ] {
            let mut on = v;
            if ui.checkbox(&mut on, label).changed() {
                act(app, cmd, json!({"table": tname, "on": on}));
            }
        }
    });
    sep(ui);
    table_style_strip(app, ui, &tname, &style);
}

/// The first page of Excel's Table Styles gallery, drawn in the ribbon. The More arrow opens the
/// full gallery (Light, Medium, Dark) as a popup.
const RIBBON_TABLE_STYLES: [&str; 7] =
    ["TableStyleLight1", "TableStyleLight2", "TableStyleLight3", "TableStyleLight4", "TableStyleLight5", "TableStyleLight6", "TableStyleLight7"];

fn table_style_strip(app: &mut SheetApp, ui: &mut Ui, tname: &str, current: &str) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        // Borrow the workbook only while painting; the session must be free for `act` afterwards.
        let clicked = {
            let Some(d) = app.session.active() else { return };
            let wb = &d.wb;
            let mut clicked = None;
            for name in RIBBON_TABLE_STYLES {
                let (r, resp) = ui.allocate_exact_size(vec2(52.0, 40.0), Sense::click());
                paint_table_swatch(ui, r, wb, name);
                if name == current {
                    ui.painter().rect_stroke(r.expand(2.5), 2.0, Stroke::new(2.0, t.accent), StrokeKind::Outside);
                }
                if resp.hovered() {
                    ui.painter().rect_stroke(r.expand(1.0), 2.0, Stroke::new(2.0, Color32::from_rgb(0xE8, 0x7D, 0x2B)), StrokeKind::Outside);
                }
                if resp.on_hover_text(name).clicked() {
                    clicked = Some(name);
                }
            }
            clicked
        };
        if let Some(name) = clicked {
            act(app, "table.style", json!({"table": tname, "style": name}));
        }
        let more = icon_button(ui, Icon::Chevron, t.text_dim, "More Table Styles", vec2(18.0, 40.0));
        anchor_keytip(app, ui, &more, &["table.style"]);
        egui::Popup::menu(&more).show(|ui| table_gallery(app, ui, "table.style"));
    });
}

pub(super) fn chart_design(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_chart() else { return };
    let ae = big_button(ui, Icon::Chart, "Add Chart\nElement", "Add Chart Element", true);
    for sequence in keytip_table::group_extension(app.keytips.prefix().unwrap_or_default(), &["chart.set"]) {
        keytip(app, ui, sequence, ae.rect.center_bottom());
    }
    egui::Popup::menu(&ae).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Legend: Bottom", "chart.set", json!({"chart": id, "legend": "bottom"})),
                ("Legend: Right", "chart.set", json!({"chart": id, "legend": "right"})),
                ("Legend: Top", "chart.set", json!({"chart": id, "legend": "top"})),
                ("Legend: None", "chart.set", json!({"chart": id, "legend": "none"})),
                ("-", "", json!(null)),
                ("Data Labels: Show", "chart.set", json!({"chart": id, "dataLabels": true})),
                ("Data Labels: None", "chart.set", json!({"chart": id, "dataLabels": false})),
                ("Data Table: With Legend Keys", "chart.addElement", json!({"chart": id, "element": "dataTable", "dataTableKeys": true})),
                ("Data Table: No Legend Keys", "chart.addElement", json!({"chart": id, "element": "dataTable", "dataTableKeys": false})),
                ("Data Table: None", "chart.addElement", json!({"chart": id, "element": "dataTable", "on": false})),
                ("Gridlines: Show", "chart.set", json!({"chart": id, "gridlines": true})),
                ("Gridlines: None", "chart.set", json!({"chart": id, "gridlines": false})),
            ],
        );
    });
    let __k = big_button(ui, Icon::Redo, "Switch\nRow/Column", "Switch Row/Column", false);
    control_keytip(app, ui, &__k, "chart.switchRowColumn");
    if __k.clicked() {
        act(app, "chart.switchRowColumn", json!({"chart": id}));
    }
    if big_button(ui, Icon::Table, "Select\nData", "Select Data", false).clicked() {
        app.open_dialog("selectData", json!({"chart": id}));
    }
    let ct = big_button(ui, Icon::ChartBar, "Change\nChart Type", "Change Chart Type", true);
    for sequence in keytip_table::group_extension(
        app.keytips.prefix().unwrap_or_default(),
        &["column", "bar", "line", "area", "pie", "doughnut", "scatter", "radar", "waterfall", "funnel", "treemap"],
    ) {
        keytip(app, ui, sequence, ct.rect.center_bottom());
    }
    egui::Popup::menu(&ct).show(|ui| {
        for (label, k, s) in [
            ("Clustered Column", "column", ""),
            ("Stacked Column", "column", "stacked"),
            ("Bar", "bar", ""),
            ("Line", "line", "markers"),
            ("Area", "area", ""),
            ("Pie", "pie", ""),
            ("Doughnut", "doughnut", ""),
            ("Scatter", "scatter", ""),
            ("Radar", "radar", ""),
            ("Pareto", "pareto", ""),
            ("Waterfall", "waterfall", ""),
            ("Funnel", "funnel", ""),
            ("Treemap", "treemap", ""),
        ] {
            if ui.button(label).clicked() {
                act(app, "chart.set", json!({"chart": id, "type": k, "subtype": s}));
            }
        }
    });
    if big_button(ui, Icon::Settings, "Format\nPane", "Format Chart pane", false).clicked() {
        app.grid.pane = Some("formatChart".into());
    }
    let __k = big_button(ui, Icon::TextBox, "Chart\nTitle", "Edit chart title", false);
    control_keytip(app, ui, &__k, "chartTitle");
    if __k.clicked() {
        app.open_dialog("chartTitle", json!({"chart": id}));
    }
    let __k = big_button(ui, Icon::Delete, "Delete\nChart", "Delete chart", false);
    control_keytip(app, ui, &__k, "chart.delete");
    if __k.clicked() {
        act(app, "chart.delete", json!({"chart": id}));
        app.clear_object_selection();
    }
    sep(ui);
    let colors = big_button(ui, Icon::Theme, "Change\nColors", "Change Colors", true);
    egui::Popup::menu(&colors).show(|ui| {
        for (label, palette) in [
            ("Colorful", "colorful"),
            ("Monochromatic", "monochrome"),
            ("Accent 1", "accent1"),
            ("Accent 2", "accent2"),
            ("Accent 3", "accent3"),
            ("Accent 4", "accent4"),
            ("Accent 5", "accent5"),
            ("Accent 6", "accent6"),
        ] {
            if ui.button(app.ui.language.tr(label)).clicked() {
                ui.close();
                act(app, "chart.changeColors", json!({"chart": id, "palette": palette}));
            }
        }
    });
    if big_button(ui, Icon::PageLayout, "Move\nChart...", "Move Chart", false).clicked() {
        app.open_dialog("moveChart", json!({}));
    }
    let layouts = big_button(ui, Icon::Chart, "Quick\nLayout", "Quick Layout", true);
    egui::Popup::menu(&layouts).show(|ui| {
        for n in 1..=6 {
            if ui.button(app.ui.language.tr_fill("Layout {n}", &[("n", &n.to_string())])).clicked() {
                ui.close();
                act(app, "chart.quickLayout", json!({"chart": id, "layout": n}));
            }
        }
    });
    super::missing::chart_design(app, ui);
}

/// Page Layout, Format, Shape Format and Slicer share Excel's Arrange group. What needs a selected
/// object is grey without one.
pub(super) fn arrange_group(app: &mut SheetApp, ui: &mut Ui) {
    use gridcraft_engine::model::ObjKind;
    let peers = same_kind_ids(app);
    ui.add_enabled_ui(peers.len() > 1, |ui| {
        let align = big_button(ui, Icon::AlignLeft, "Align", "Lines up all the objects of this kind on the sheet", true);
        egui::Popup::menu(&align).show(|ui| {
            for (label, how) in [
                ("Align Left", "left"),
                ("Align Center", "center"),
                ("Align Right", "right"),
                ("Align Top", "top"),
                ("Align Middle", "middle"),
                ("Align Bottom", "bottom"),
            ] {
                if ui.button(app.ui.language.tr(label)).clicked() {
                    let mut params = object_params(app);
                    params["ids"] = json!(peers);
                    params["align"] = json!(how);
                    act(app, "arrange.align", params);
                    ui.close();
                }
            }
        });
    });
    ui.add_enabled_ui(app.selected_object.is_some(), |ui| {
        object_button(app, ui, Icon::ChevronUp, "Bring\nForward", "arrange.bringForward");
        object_button(app, ui, Icon::Chevron, "Send\nBackward", "arrange.sendBackward");
    });
    // Only drawn shapes turn: charts, pictures and slicers have no angle, and ink none either.
    let turning = app.selected_object.filter(|o| o.kind == ObjKind::Shape).and_then(|o| {
        let shapes = &app.session.active()?.wb.active()?.shapes;
        shapes.iter().find(|s| s.id == o.id && s.kind != gridcraft_engine::model::ShapeKind::Ink).map(|s| f64::from(s.rotation))
    });
    ui.add_enabled_ui(turning.is_some(), |ui| {
        let rotate = big_button(ui, Icon::Orientation, "Rotate", "Select a shape to turn it", true);
        let Some(angle) = turning else { return };
        egui::Popup::menu(&rotate).show(|ui| {
            for (label, to) in [("Rotate Right 90°", angle + 90.0), ("Rotate Left 90°", angle + 270.0), ("Turn Upright", 0.0)] {
                if ui.button(app.ui.language.tr(label)).clicked() {
                    ui.close();
                    let mut params = object_params(app);
                    params["rotation"] = json!(to.rem_euclid(360.0));
                    act(app, "object.move", params);
                }
            }
        });
    });
    run_button(app, ui, Icon::SheetList, "Selection\nPane...", "arrange.selectionPane");
}

/// The ids of every object on the sheet of the selected object's kind.
fn same_kind_ids(app: &SheetApp) -> Vec<u32> {
    use gridcraft_engine::model::ObjKind;
    let Some(kind) = app.selected_object.map(|o| o.kind) else { return Vec::new() };
    let Some(sheet) = app.session.active().and_then(|d| d.wb.active()) else { return Vec::new() };
    match kind {
        ObjKind::Chart => sheet.charts.iter().map(|c| c.id).collect(),
        ObjKind::Image => sheet.images.iter().map(|c| c.id).collect(),
        ObjKind::Slicer => sheet.slicers.iter().map(|c| c.id).collect(),
        ObjKind::Shape => sheet.shapes.iter().map(|c| c.id).collect(),
        ObjKind::Equation | ObjKind::Control => Vec::new(),
    }
}

/// Chart Format tab: the arrange commands plus the chart shape commands.
pub(super) fn format_tab(app: &mut SheetApp, ui: &mut Ui) {
    if big_button(ui, Icon::Settings, "Format\nSelection", "Format Chart pane", false).clicked() {
        app.grid.pane = Some("formatChart".into());
    }
    chart_fill(app, ui);
    sep(ui);
    arrange_group(app, ui);
    super::missing::format_chart(app, ui);
}

/// Shape Format tab for a selected shape or picture.
pub(super) fn shape_format(app: &mut SheetApp, ui: &mut Ui) {
    // A picture has no fill or outline of its own.
    if app.selected_object.is_some_and(|o| o.kind == gridcraft_engine::model::ObjKind::Shape) {
        shape_style(app, ui);
        sep(ui);
    }
    arrange_group(app, ui);
    super::missing::shape_format(app, ui);
}

/// Slicer tab: the same arrange commands Excel puts on a selected slicer.
pub(super) fn slicer_tab(app: &mut SheetApp, ui: &mut Ui) {
    arrange_group(app, ui);
    super::missing::slicer(app, ui);
}

/// Charts the PivotTable under the cursor, or offers PivotTables to chart when there is none.
fn pivot_chart(app: &mut SheetApp) {
    if pivot_at_cursor(app).is_some() {
        act(app, "insert.pivotChart", json!({}));
    } else {
        app.open_dialog("recommendedPivots", json!({"chart": true}));
    }
}

/// Insert › PivotChart and Recommended PivotTables as buttons of their own. They stand after
/// Symbol: next to PivotTable they push Equation and Symbol off a 1400-point window.
pub(super) fn pivot_insert_buttons(app: &mut SheetApp, ui: &mut Ui) {
    if big_button(ui, Icon::Chart, "PivotChart", "PivotChart", false).clicked() {
        pivot_chart(app);
    }
    if big_button(ui, Icon::Table, "Recommended\nPivotTables", "Recommended PivotTables", false).clicked() {
        app.open_dialog("recommendedPivots", json!({}));
    }
}

/// Insert › PivotTable, with PivotChart and Recommended PivotTables in its menu too.
pub(super) fn pivot_table_button(app: &mut SheetApp, ui: &mut Ui) {
    let (button, arrow) = big_split_button(ui, Icon::PivotTable, "PivotTable", "PivotTable");
    control_keytip(app, ui, &button, "insert.pivotTable");
    if button.clicked() {
        act(app, "insert.pivotTable", json!({}));
    }
    egui::Popup::menu(&arrow).show(|ui| {
        if ui.button(app.ui.language.tr("PivotChart")).clicked() {
            ui.close();
            pivot_chart(app);
        }
        if ui.button(app.ui.language.tr("Recommended PivotTables")).clicked() {
            ui.close();
            app.open_dialog("recommendedPivots", json!({}));
        }
    });
}

fn pivot_at_cursor(app: &SheetApp) -> Option<gridcraft_engine::model::PivotTable> {
    let d = app.session.active()?;
    let cell = d.selection.active;
    d.wb.active()?.pivots.iter().find(|p| p.last_range.is_some_and(|r| r.contains(cell))).cloned()
}

/// PivotTable Analyze.
pub(super) fn pivot_analyze(app: &mut SheetApp, ui: &mut Ui) {
    let Some(pivot) = pivot_at_cursor(app) else { return };
    run_button(app, ui, Icon::PivotTable, "PivotChart", "insert.pivotChart");
    run_button(app, ui, Icon::Table, "Recommended\nPivotTables", "insert.recommendedPivotTables");
    if big_button(ui, Icon::SheetList, "Field\nList", "Shows or hides the field list", false).clicked() {
        app.grid.pivot_pane_hidden = !app.grid.pivot_pane_hidden;
    }
    let settings = big_button(ui, Icon::Settings, "Field\nSettings", "Field Settings", false);
    if settings.clicked() {
        app.open_dialog("pivotValueField", json!({}));
    }
    for (icon, label, collapse) in [(Icon::Minus, "Collapse\nField", true), (Icon::Plus, "Expand\nField", false)] {
        let button = big_button(ui, icon, label, label, true);
        egui::Popup::menu(&button).show(|ui| {
            for field in pivot.rows.iter().chain(&pivot.columns) {
                if ui.button(field.caption.as_deref().unwrap_or(&field.source_col)).clicked() {
                    ui.close();
                    act(app, "pivot.collapse", json!({"pivot": pivot.name, "field": field.source_col, "collapse": collapse}));
                }
            }
        });
    }
    sep(ui);
    run_button(app, ui, Icon::Redo, "Refresh", "pivot.refresh");
    for (icon, label, tip, box_name) in [
        (Icon::Table, "Change Data\nSource...", "Change Data Source", "pivotSource"),
        (Icon::Settings, "Options", "PivotTable Options", "pivotOptions"),
    ] {
        if big_button(ui, icon, label, tip, false).clicked() {
            app.open_dialog(box_name, json!({}));
        }
    }
    super::missing::pivot_analyze(app, ui);
}

/// PivotTable Design. The test calls this tab Design.
pub(super) fn pivot_design(app: &mut SheetApp, ui: &mut Ui) {
    for (icon, label, rows) in [
        (
            Icon::Subtotal,
            "Subtotals",
            vec![
                ("Do Not Show Subtotals", "pivot.subtotals", json!({"mode": "none"})),
                ("Show at Bottom of Group", "pivot.subtotals", json!({"mode": "bottom"})),
                ("Show at Top of Group", "pivot.subtotals", json!({"mode": "top"})),
            ],
        ),
        (
            Icon::Sum,
            "Grand\nTotals",
            vec![
                ("Off for Rows and Columns", "pivot.grandTotals", json!({"mode": "off"})),
                ("On for Rows and Columns", "pivot.grandTotals", json!({"mode": "on"})),
                ("On for Rows Only", "pivot.grandTotals", json!({"mode": "rows"})),
                ("On for Columns Only", "pivot.grandTotals", json!({"mode": "columns"})),
            ],
        ),
        (
            Icon::PageLayout,
            "Report\nLayout",
            vec![
                ("Compact Form", "pivot.reportLayout", json!({"layout": "compact"})),
                ("Outline Form", "pivot.reportLayout", json!({"layout": "outline"})),
                ("Tabular Form", "pivot.reportLayout", json!({"layout": "tabular"})),
            ],
        ),
        (
            Icon::Table,
            "PivotTable\nStyles",
            vec![
                ("Light", "pivot.style", json!({"style": "PivotStyleLight16"})),
                ("Medium", "pivot.style", json!({"style": "PivotStyleMedium9"})),
                ("Dark", "pivot.style", json!({"style": "PivotStyleDark2"})),
            ],
        ),
    ] {
        let button = big_button(ui, icon, label, label, true);
        egui::Popup::menu(&button).show(|ui| menu_items(app, ui, &rows));
    }
    // Style Options: on/off buttons that show their state, grey without a PivotTable.
    let pivot = pivot_at_cursor(app);
    let has_pivot = pivot.is_some();
    for (label, key, on) in [
        ("Row\nHeaders", "rowHeaders", pivot.as_ref().is_some_and(|p| p.row_headers)),
        ("Column\nHeaders", "columnHeaders", pivot.as_ref().is_some_and(|p| p.column_headers)),
        ("Banded\nRows", "bandedRows", pivot.as_ref().is_some_and(|p| p.banded_rows)),
        ("Banded\nColumns", "bandedColumns", pivot.as_ref().is_some_and(|p| p.banded_columns)),
    ] {
        let name = app.ui.language.tr(label).replace('\n', " ");
        let button = ui
            .add_enabled_ui(has_pivot, |ui| {
                let button = big_button(ui, Icon::Table, label, label, false);
                if on {
                    let edge = Stroke::new(1.5, ui.visuals().selection.stroke.color);
                    ui.painter().rect_stroke(button.rect, 3.0, edge, StrokeKind::Inside);
                }
                button
            })
            .inner;
        button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, has_pivot, on, name.clone()));
        if button.clicked()
            && let Some(p) = &pivot
        {
            act(app, "pivot.layout", json!({"pivot": p.name, key: !on}));
        }
    }
    // Blank Rows: one blank line after each item of the outer row fields.
    let blank_enabled = pivot.as_ref().is_some_and(|p| p.rows.len() >= 2);
    let name = pivot.as_ref().map(|p| p.name.clone());
    let blank_rows = [
        ("Insert Blank Line after Each Item", "pivot.layout", json!({"pivot": name, "blankRows": true})),
        ("Remove Blank Line after Each Item", "pivot.layout", json!({"pivot": name, "blankRows": false})),
    ];
    ui.add_enabled_ui(blank_enabled, |ui| {
        let button = big_button(ui, Icon::Table, "Blank\nRows", "Blank Rows", true);
        egui::Popup::menu(&button).show(|ui| menu_items(app, ui, &blank_rows));
    });
}

/// Shape Fill on the chart Format tab: a colour for one series of the selected chart.
fn chart_fill(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_chart() else { return };
    let series: Vec<String> = app
        .session
        .active()
        .and_then(|d| d.wb.active()?.charts.iter().find(|c| c.id == id).map(|c| c.series.len()))
        .map(|n| (1..=n.min(50)).map(|i| app.ui.language.tr_fill("Series {n}", &[("n", &i.to_string())])).collect())
        .unwrap_or_default();
    let button = big_button(ui, Icon::Fill, "Shape\nFill", "Shape Fill", true);
    control_keytip(app, ui, &button, "chart.shapeFill");
    egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let memory = egui::Id::unique(("gridcraft.chart_fill_series", id));
        let mut chosen: usize = ui.data(|d| d.get_temp(memory)).unwrap_or(0).min(series.len().saturating_sub(1));
        if series.len() > 1 {
            for (i, name) in series.iter().enumerate() {
                if ui.radio_value(&mut chosen, i, name).changed() {
                    ui.data_mut(|d| d.insert_temp(memory, chosen));
                }
            }
            ui.separator();
        }
        if let Some(color) = crate::widgets::color_palette(ui, &super::controls::theme_colors(app), "Automatic") {
            let mut params = json!({"kind": "chart", "id": id, "series": chosen});
            if color != "none" {
                params["color"] = json!(color);
            }
            act(app, "chart.shapeFill", params);
            ui.close();
        }
    });
}

/// Shape Fill and Shape Outline of the selected shape, each with a colour menu.
fn shape_style(app: &mut SheetApp, ui: &mut Ui) {
    for (label, tip, id) in [("Shape\nFill", "Shape Fill", "chart.shapeFill"), ("Shape\nOutline", "Shape Outline", "chart.shapeOutline")] {
        let button = big_button(ui, Icon::Fill, label, tip, true);
        control_keytip(app, ui, &button, id);
        egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            if let Some(color) = crate::widgets::color_palette(ui, &super::controls::theme_colors(app), "Automatic") {
                let mut params = object_params(app);
                params["color"] = json!(if color == "none" { "#5B9BD5" } else { &color });
                act(app, id, params);
                ui.close();
            }
        });
    }
}

fn object_button(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, id: &str) {
    let button = big_button(ui, icon, label, label, false);
    control_keytip(app, ui, &button, id);
    if button.clicked() {
        act(app, id, object_params(app));
    }
}
