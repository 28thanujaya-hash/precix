use super::controls::{act, anchor_keytip, control_keytip, keytip, menu_items, run_button, sep};
use super::galleries::{paint_table_swatch, table_gallery};
use super::{Color32, Icon, Sense, SheetApp, Stroke, StrokeKind, Tokens, Ui, big_button, icon_button, json, keytip_table, vec2};

/// Draws the Table Design tab: rename, resize, remove duplicates, convert to range, slicer, table options and the style strip.
pub(super) fn table_design(app: &mut SheetApp, ui: &mut Ui) {
    let Some((tname, header, totals, banded, banded_c, first, last, filter, style)) = app.session.active().and_then(|d| {
        let sh = d.wb.active()?;
        let t = sh.table_at(d.selection.active)?;
        Some((t.name.clone(), t.header_row, t.totals_row, t.banded_rows, t.banded_cols, t.first_col, t.last_col, t.filter_button, t.style.clone()))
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
    let __k = big_button(ui, Icon::Table, "Convert\nto Range", "Convert to Range", false);
    control_keytip(app, ui, &__k, "table.convertToRange");
    if __k.clicked() {
        act(app, "table.convertToRange", json!({"table": tname}));
    }
    sep(ui);
    if big_button(ui, Icon::Filter, "Insert\nSlicer", "Insert Slicer", false).clicked() {
        act(app, "table.insertSlicer", json!({"table": tname}));
    }
    run_button(app, ui, Icon::Settings, "Properties", "file.properties");
    run_button(app, ui, Icon::Redo, "Refresh", "pivot.refresh");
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
        app.selected_object = None;
    }
    sep(ui);
    run_button(app, ui, Icon::Theme, "Change\nColors", "chart.changeColors");
    run_button(app, ui, Icon::PageLayout, "Move\nChart...", "chart.move");
    run_button(app, ui, Icon::Chart, "Quick\nLayout", "chart.quickLayout");
    super::missing::chart_design(app, ui);
}

/// Page Layout, Format, Shape Format and Slicer share Excel's Arrange group.
pub(super) fn arrange_group(app: &mut SheetApp, ui: &mut Ui) {
    let align = big_button(ui, Icon::AlignLeft, "Align", "Align", true);
    egui::Popup::menu(&align).show(|ui| {
        for (label, how) in [
            ("Align Left", "left"),
            ("Align Center", "center"),
            ("Align Right", "right"),
            ("Align Top", "top"),
            ("Align Middle", "middle"),
            ("Align Bottom", "bottom"),
        ] {
            if ui.button(label).clicked() {
                let mut params = object_params(app);
                params["align"] = json!(how);
                act(app, "arrange.align", params);
                ui.close();
            }
        }
    });
    object_button(app, ui, Icon::ChevronUp, "Bring\nForward", "arrange.bringForward");
    object_button(app, ui, Icon::Chevron, "Send\nBackward", "arrange.sendBackward");
    object_button(app, ui, Icon::Group, "Group", "arrange.group");
    object_button(app, ui, Icon::Orientation, "Rotate", "arrange.rotate");
    run_button(app, ui, Icon::SheetList, "Selection\nPane...", "arrange.selectionPane");
}

/// Chart Format tab: the arrange commands plus the chart shape commands.
pub(super) fn format_tab(app: &mut SheetApp, ui: &mut Ui) {
    run_button(app, ui, Icon::Settings, "Format\nSelection", "chart.formatSelection");
    shape_style(app, ui);
    sep(ui);
    arrange_group(app, ui);
    super::missing::format_chart(app, ui);
}

/// Shape Format tab for a selected shape or picture.
pub(super) fn shape_format(app: &mut SheetApp, ui: &mut Ui) {
    shape_style(app, ui);
    sep(ui);
    arrange_group(app, ui);
    super::missing::shape_format(app, ui);
}

/// Slicer tab: the same arrange commands Excel puts on a selected slicer.
pub(super) fn slicer_tab(app: &mut SheetApp, ui: &mut Ui) {
    arrange_group(app, ui);
    super::missing::slicer(app, ui);
}

/// PivotTable Analyze.
pub(super) fn pivot_analyze(app: &mut SheetApp, ui: &mut Ui) {
    run_button(app, ui, Icon::PivotTable, "PivotChart", "insert.pivotChart");
    run_button(app, ui, Icon::Table, "Recommended\nPivotTables", "insert.recommendedPivotTables");
    run_button(app, ui, Icon::Filter, "Insert\nSlicer...", "table.insertSlicer");
    sep(ui);
    run_button(app, ui, Icon::SheetList, "Field\nList", "pivot.fieldList");
    run_button(app, ui, Icon::Settings, "Field\nSettings", "pivot.valueSettings");
    run_button(app, ui, Icon::Minus, "Collapse\nField", "pivot.collapse");
    sep(ui);
    run_button(app, ui, Icon::Redo, "Refresh", "pivot.refresh");
    run_button(app, ui, Icon::Table, "Change Data\nSource...", "pivot.changeSource");
    run_button(app, ui, Icon::Settings, "Options", "file.options");
    super::missing::pivot_analyze(app, ui);
}

/// PivotTable Design. The test calls this tab Design.
pub(super) fn pivot_design(app: &mut SheetApp, ui: &mut Ui) {
    run_button(app, ui, Icon::Subtotal, "Subtotals", "pivot.subtotals");
    run_button(app, ui, Icon::Sum, "Grand\nTotals", "pivot.grandTotals");
    run_button(app, ui, Icon::PageLayout, "Report\nLayout", "pivot.reportLayout");
    sep(ui);
    run_button(app, ui, Icon::Table, "Banded\nRows", "table.bandedRows");
    run_button(app, ui, Icon::Table, "Banded\nColumns", "table.bandedColumns");
    super::missing::pivot_design(app, ui);
}

fn shape_style(app: &mut SheetApp, ui: &mut Ui) {
    for (label, id, color) in [("Shape\nFill", "chart.shapeFill", "#5B9BD5"), ("Shape\nOutline", "chart.shapeOutline", "#2F5496")] {
        let button = big_button(ui, Icon::Fill, label, label, false);
        control_keytip(app, ui, &button, id);
        if button.clicked() {
            let mut params = object_params(app);
            params["color"] = json!(color);
            act(app, id, params);
        }
    }
}

fn object_button(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, id: &str) {
    let button = big_button(ui, icon, label, label, false);
    control_keytip(app, ui, &button, id);
    if button.clicked() {
        act(app, id, object_params(app));
    }
}

fn object_params(app: &SheetApp) -> serde_json::Value {
    match app.selected_object {
        Some(object) => json!({"kind": object.kind.name(), "id": object.id, "ids": [object.id]}),
        None => json!({}),
    }
}
