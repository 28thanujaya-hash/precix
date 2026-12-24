//! Right-hand task panes: Comments, Watch Window, Selection Pane, Navigation, Format Chart, Format Shape.

use egui::{Color32, Ui, vec2};
use serde_json::{Value as Json, json};

use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::{ObjKind, ObjRef, Shape, ShapeKind, Visibility, Workbook};

use crate::SheetApp;
use crate::theme::{self, Tokens};

pub fn show(app: &mut SheetApp, ui: &mut Ui) {
    // The Comments pane is engine state (`review.showComments`, so agents can drive it); the other
    // panes are UI state. One pane shows at a time: opening another one closes Comments.
    if app.grid.pane.as_deref() == Some("comments") {
        app.grid.pane = None;
        app.run_or_alert("review.showComments", json!({"on": true}));
    } else if app.grid.pane.is_some() && app.session.comments_pane {
        app.run_or_alert("review.showComments", json!({"on": false}));
    }
    let Some(pane) = app.grid.pane.clone().or_else(|| app.session.comments_pane.then(|| "comments".to_string())) else { return };
    let t = Tokens::get(ui.ctx());
    // Capped at half the window so a pane can never cover the sheet, whatever its content asks for.
    let max = (ui.available_width() / 2.0).max(300.0);
    let panel = egui::Panel::right("task_pane").default_size(300.0).max_size(max).resizable(true);
    panel.frame(egui::Frame::NONE.fill(t.ribbon).inner_margin(10)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let title = match pane.as_str() {
                "comments" => "Comments",
                "watch" => "Watch Window",
                "selection" => "Selection",
                "navigation" => "Navigation",
                "performance" => "Workbook Performance",
                "formatChart" => "Format Chart Area",
                "formatShape" => "Format Shape",
                "officeClipboard" => "Clipboard",
                _ => "",
            };
            ui.label(egui::RichText::new(title).font(theme::ui_bold(15.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::widgets::icon_button(ui, crate::icons::Icon::Close, t.text_dim, "Close", vec2(22.0, 22.0)).clicked() {
                    if pane == "comments" {
                        app.run_or_alert("review.showComments", json!({"on": false}));
                    }
                    app.grid.pane = None;
                }
            });
        });
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| match pane.as_str() {
            "comments" => comments(app, ui),
            "watch" => watch(app, ui),
            "selection" => selection(app, ui),
            "navigation" => navigation(app, ui),
            "performance" => performance(app, ui),
            "formatChart" => format_chart(app, ui),
            "formatShape" => format_shape(app, ui),
            "officeClipboard" => office_clipboard(app, ui),
            _ => {}
        });
    });
}

/// The Office Clipboard pane: copies and cuts made in this program, newest first. Clicking an
/// entry pastes it at the selected cell; entries can be removed one by one, all pasted below one
/// another, or all cleared.
fn office_clipboard(app: &mut SheetApp, ui: &mut Ui) {
    let list = app.session.run("officeClipboard.list", json!({})).unwrap_or(Json::Null);
    let entries = list.get("entries").and_then(Json::as_array).cloned().unwrap_or_default();
    let empty = entries.is_empty();
    let mut action: Option<(&'static str, Json)> = None;
    ui.horizontal(|ui| {
        let paste_all = ui.add_enabled(!empty, egui::Button::new(app.ui.language.tr("Paste All")));
        if paste_all.clicked() {
            action = Some(("officeClipboard.pasteAll", json!({})));
        }
        let clear_all = ui.add_enabled(!empty, egui::Button::new(app.ui.language.tr("Clear All")));
        if clear_all.clicked() {
            action = Some(("officeClipboard.clear", json!({})));
        }
    });
    ui.separator();
    if empty {
        ui.label(egui::RichText::new(app.ui.language.tr("Nothing is on the Clipboard yet. Copy or cut cells to add them here.")).italics());
        return;
    }
    let mut paste_index = None;
    let mut remove_index = None;
    for entry in &entries {
        let index = entry["index"].as_u64().unwrap_or(0);
        let summary = entry["summary"].as_str().unwrap_or("").to_string();
        ui.horizontal(|ui| {
            let accessible = summary.replace('\n', " ");
            let paste = ui.add(egui::Button::new(summary.as_str()));
            paste.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &accessible));
            if paste.clicked() {
                paste_index = Some(index);
            }
            if ui.small_button(app.ui.language.tr("Remove")).clicked() {
                remove_index = Some(index);
            }
        });
        ui.add_space(4.0);
    }
    if let Some(index) = paste_index {
        action = Some(("officeClipboard.paste", json!({"index": index})));
    }
    if let Some(index) = remove_index {
        action = Some(("officeClipboard.remove", json!({"index": index})));
    }
    if let Some((id, params)) = action {
        app.run_or_alert(id, params);
    }
}

/// Lists comments and replies, links each to its cell, and runs delete/resolve/reopen/reply commands.
fn comments(app: &mut SheetApp, ui: &mut Ui) {
    let Some(d) = app.session.active() else { return };
    let Some(sh) = d.wb.active() else { return };
    let sheet_key = (d.uid, sh.uid.get());
    let list: Vec<(String, gridcraft_engine::model::Comment)> = sh.comments.iter().map(|(c, m)| (c.a1(), m.clone())).collect();
    if list.is_empty() {
        ui.label(egui::RichText::new("No comments on this sheet yet. Select a cell and choose New Comment.").italics());
    }
    let t = crate::theme::Tokens::get(ui.ctx());
    for (cell, c) in list {
        egui::Frame::NONE
            .fill(if c.resolved { t.window } else { t.menu_bg })
            .corner_radius(6.0)
            .inner_margin(8.0)
            .stroke(egui::Stroke::new(1.0, t.separator))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut show_thread = |ui: &mut Ui, author: &str, text: &str, replies: &[(String, String)], resolved: bool| {
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(egui::RichText::new(&cell).strong()).clicked() {
                            let _ = app.run("selection.set", json!({"cell": cell}));
                            app.grid.ensure_visible = true;
                        }
                        ui.label(egui::RichText::new(author).color(t.text_dim));
                        if resolved {
                            ui.label(egui::RichText::new("Resolved").small().color(t.accent));
                        }
                    });
                    ui.label(text);
                    for (a, txt) in replies {
                        ui.label(egui::RichText::new(format!("↳ {a}: {txt}")).color(t.text));
                    }
                };
                for thread in &c.other_threads {
                    show_thread(ui, &thread.author, &thread.text, &thread.replies, thread.resolved);
                    ui.separator();
                }
                show_thread(ui, &c.author, &c.text, &c.replies, c.resolved);
                let key = egui::Id::unique(("comment_reply", sheet_key, &cell));
                let uid = c.uid.get();
                let mut draft = ui
                    .ctx()
                    .data(|m| m.get_temp::<(u64, String)>(key))
                    .filter(|(thread, _)| *thread == uid)
                    .map(|(_, text)| text)
                    .unwrap_or_default();
                // Buttons first, right to left, so the reply field gets exactly the width they leave:
                // a field sized by a guess wider than the row pushes the resizable pane wider every frame.
                ui.horizontal(|ui| {
                    // Promoting a thread changes the number of widgets above this row. Keep
                    // focus on the same controls when the card stays at the same cell.
                    let id = ui.make_persistent_id(("thread-controls", sheet_key, &cell));
                    let row = egui::UiBuilder::new().scope_id(id).layout(egui::Layout::right_to_left(egui::Align::Center));
                    ui.scope_builder(row, |ui| {
                        let delete = ui.small_button("Delete").clicked();
                        if ui.small_button(if c.resolved { "Reopen" } else { "Resolve" }).clicked() {
                            app.run_or_alert("review.resolveComment", json!({"cell": cell, "resolved": !c.resolved}));
                        }
                        let send = ui.small_button("Send").clicked();
                        let r = ui.add(egui::TextEdit::singleline(&mut draft).hint_text("Reply…").desired_width(ui.available_width()));
                        if delete {
                            match app.run("review.deleteComment", json!({"cell": cell, "primaryOnly": true})) {
                                // An earlier thread may now be primary at the same cell.
                                Ok(_) => draft.clear(),
                                Err(error) => app.alert(error),
                            }
                        } else if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) || send) && !draft.is_empty() {
                            app.run_or_alert("review.replyComment", json!({"cell": cell, "text": draft}));
                            draft.clear();
                        }
                    });
                });
                ui.ctx().data_mut(|m| {
                    if draft.is_empty() {
                        m.remove::<(u64, String)>(key);
                    } else {
                        m.insert_temp(key, (uid, draft));
                    }
                });
            });
        ui.add_space(6.0);
    }
}

/// Adds the active cell, lists watch values and formulas, and removes watched entries.
fn watch(app: &mut SheetApp, ui: &mut Ui) {
    if ui.button("Add Watch (active cell)").clicked()
        && let Some(d) = app.session.active()
        && let Some(sh) = d.wb.active()
    {
        let r = format!("{}!{}", gridcraft_engine::formula::quote_sheet(&sh.name), d.selection.active.a1());
        let _ = app.session.run("formulas.watchWindow", json!({"add": r}));
    }
    let list = app.session.run("formulas.watchWindow", json!({})).unwrap_or(Json::Null);
    egui::Grid::new("watch_grid").striped(true).num_columns(4).show(ui, |ui| {
        ui.strong("Cell");
        ui.strong("Value");
        ui.strong("Formula");
        ui.label("");
        ui.end_row();
        for w in list.as_array().cloned().unwrap_or_default() {
            let cell = w["cell"].as_str().unwrap_or("").to_string();
            ui.label(&cell);
            ui.label(w["value"].as_str().unwrap_or(""));
            ui.label(w["formula"].as_str().unwrap_or(""));
            if crate::widgets::icon_button(ui, crate::icons::Icon::Close, Tokens::get(ui.ctx()).text_dim, "Delete", vec2(18.0, 18.0)).clicked() {
                let _ = app.session.run("formulas.watchWindow", json!({"remove": cell}));
            }
            ui.end_row();
        }
    });
}

/// Lists the sheet's objects and dispatches select, bring-forward, send-backward and delete.
fn selection(app: &mut SheetApp, ui: &mut Ui) {
    let list = app.session.run("arrange.selectionPane", json!({})).unwrap_or(Json::Null);
    let items = list.as_array().cloned().unwrap_or_default();
    if items.is_empty() {
        ui.label(egui::RichText::new("There are no shapes, pictures or charts on this sheet.").italics());
    }
    for it in items.iter().rev() {
        let kind = it["kind"].as_str().unwrap_or("").to_string();
        let id = it["id"].as_u64().unwrap_or(0) as u32;
        let obj = ObjKind::parse(&kind).map(|k| ObjRef::new(k, id));
        ui.horizontal(|ui| {
            let sel = obj.is_some() && app.selected_object == obj;
            if ui.selectable_label(sel, it["name"].as_str().unwrap_or("")).clicked() {
                app.selected_ink.clear();
                app.selected_object = obj;
            }
            if ui.small_button("▲").on_hover_text("Bring Forward").clicked() {
                app.run_or_alert("arrange.bringForward", json!({"kind": kind, "id": id}));
            }
            if ui.small_button("▼").on_hover_text("Send Backward").clicked() {
                app.run_or_alert("arrange.sendBackward", json!({"kind": kind, "id": id}));
            }
            if crate::widgets::icon_button(ui, crate::icons::Icon::Close, Tokens::get(ui.ctx()).text_dim, "Delete", vec2(18.0, 18.0)).clicked() {
                app.run_or_alert("object.delete", json!({"kind": kind, "id": id}));
            }
        });
    }
}

/// Where a Navigation pane row goes.
#[derive(Clone)]
enum NavAction {
    Sheet { sheet: usize },
    Range { sheet: usize, range: String },
    Name { sheet: usize, name: String },
    Object { sheet: usize, id: u32, anchor: CellRef },
}

/// One row of the Navigation pane: a sheet or something under it.
struct NavRow {
    label: String,
    depth: u8,
    sheet: usize,
    action: NavAction,
}

/// The Navigation pane's built rows and what they were built from.
pub(crate) struct NavigationCache {
    doc: u64,
    revision: u64,
    workbook: usize,
    sheets: Vec<(u64, String, Visibility)>,
    rows: Vec<NavRow>,
}

/// The Workbook Performance pane's last `review.checkPerformance` answer.
pub(crate) struct PerformanceCache {
    doc: u64,
    revision: u64,
    workbook: usize,
    result: Json,
}

/// Review › Check Performance: lists the empty cells carrying formatting beyond each sheet's
/// used rectangle, with Optimize Sheet and Optimize All buttons.
fn performance(app: &mut SheetApp, ui: &mut Ui) {
    let Some((doc, revision, workbook)) = app.session.active().map(|d| (d.uid, d.revision, std::sync::Arc::as_ptr(&d.wb) as usize)) else {
        ui.label(egui::RichText::new("No workbook is open.").italics());
        return;
    };
    let stale = !app.grid.performance_cache.as_ref().is_some_and(|c| c.doc == doc && c.revision == revision && c.workbook == workbook);
    if stale {
        let result = app.session.run("review.checkPerformance", json!({})).unwrap_or(Json::Null);
        app.grid.performance_cache = Some(PerformanceCache { doc, revision, workbook, result });
    }
    let sheets = app.grid.performance_cache.as_ref().and_then(|c| c.result.get("sheets")).and_then(Json::as_array).cloned().unwrap_or_default();
    let total: u64 = sheets.iter().map(|s| s["optimizable"].as_u64().unwrap_or(0)).sum();
    if ui.add_enabled(total > 0, egui::Button::new("Optimize All")).clicked() {
        app.run_or_alert("review.optimizeSheet", json!({"all": true}));
    }
    ui.separator();
    for sheet in &sheets {
        let name = sheet["sheet"].as_str().or_else(|| sheet["name"].as_str()).unwrap_or("");
        let count = sheet["optimizable"].as_u64().unwrap_or(0);
        let index = sheet["index"].as_u64().unwrap_or(0) as usize;
        ui.label(egui::RichText::new(name).strong());
        if count == 0 {
            ui.label("Nothing to optimize on this sheet.");
        } else {
            let cells = if count == 1 { "cell" } else { "cells" };
            ui.label(format!("{count} empty {cells} with formatting can be optimized."));
            if ui.button("Optimize Sheet").clicked() {
                app.run_or_alert("review.optimizeSheet", json!({"sheet": index}));
            }
        }
        ui.add_space(6.0);
    }
}

/// The Navigation pane: every visible sheet with its tables, PivotTables, charts, pictures, shapes
/// and defined names. The list is filtered as the search is typed, and only the rows in view are
/// laid out each frame.
fn navigation(app: &mut SheetApp, ui: &mut Ui) {
    let mut query = std::mem::take(&mut app.grid.navigation_search);
    ui.horizontal(|ui| {
        let label = ui.label("Search");
        ui.add(
            egui::TextEdit::singleline(&mut query)
                .hint_text("Find a sheet, table, chart, picture, shape or name")
                .desired_width(ui.available_width()),
        )
        .labelled_by(label.id);
    });
    app.grid.navigation_search = query.clone();
    let Some((doc, revision, workbook, sheets, active_sheet)) = app.session.active().map(|d| {
        (
            d.uid,
            d.revision,
            std::sync::Arc::as_ptr(&d.wb) as usize,
            d.wb.sheets.iter().map(|s| (s.uid.get(), s.name.clone(), s.visibility)).collect::<Vec<_>>(),
            d.wb.active_sheet(),
        )
    }) else {
        ui.label(egui::RichText::new("No workbook is open.").italics());
        return;
    };
    let stale =
        !app.grid.navigation_cache.as_ref().is_some_and(|c| c.doc == doc && c.revision == revision && c.workbook == workbook && c.sheets == sheets);
    if stale {
        let rows = app.session.active().map(|d| navigation_rows(&d.wb)).unwrap_or_default();
        app.grid.navigation_cache = Some(NavigationCache { doc, revision, workbook, sheets, rows });
    }
    let query = query.trim().to_lowercase();
    let selected_object = app.selected_object;
    let clicked = {
        let Some(cache) = app.grid.navigation_cache.as_ref() else { return };
        let rows = &cache.rows;
        let filtered: Option<Vec<&NavRow>> = if query.is_empty() {
            None
        } else {
            let hits: std::collections::HashSet<usize> =
                rows.iter().filter(|r| r.depth > 0 && r.label.to_lowercase().contains(&query)).map(|r| r.sheet).collect();
            Some(rows.iter().filter(|r| r.label.to_lowercase().contains(&query) || (r.depth == 0 && hits.contains(&r.sheet))).collect())
        };
        let count = filtered.as_ref().map_or(rows.len(), Vec::len);
        let mut clicked = None;
        if count == 0 {
            ui.label(egui::RichText::new("No matching entries.").italics());
        } else {
            let row_height = ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y;
            egui::ScrollArea::vertical().auto_shrink([false, true]).show_rows(ui, row_height, count, |ui, range| {
                for i in range {
                    let row = match &filtered {
                        Some(list) => list[i],
                        None => &rows[i],
                    };
                    let selected = if row.depth == 0 {
                        row.sheet == active_sheet
                    } else {
                        matches!(&row.action, NavAction::Object { id, .. } if selected_object.is_some_and(|o| o.id == *id))
                    };
                    ui.allocate_ui_with_layout(vec2(ui.available_width(), row_height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add_space(row.depth as f32 * 14.0);
                        if ui.selectable_label(selected, &row.label).clicked() {
                            clicked = Some(row.action.clone());
                        }
                    });
                }
            });
        }
        clicked
    };
    if let Some(action) = clicked {
        navigation_go(app, action);
    }
}

/// Builds the Navigation pane's rows from sheet metadata only; no cell is read or walked.
fn navigation_rows(wb: &Workbook) -> Vec<NavRow> {
    let visible: Vec<usize> = wb.sheets.iter().enumerate().filter(|(_, s)| s.visibility == Visibility::Visible).map(|(i, _)| i).collect();
    let Some(&first_visible) = visible.first() else { return Vec::new() };
    let mut names_by_sheet: Vec<Vec<String>> = vec![Vec::new(); wb.sheets.len()];
    for n in wb.names.iter() {
        if n.hidden {
            continue;
        }
        let sheet = match n.scope {
            Some(i) if wb.sheet(i).is_some_and(|s| s.visibility == Visibility::Visible) => Some(i),
            Some(_) => None,
            None => {
                let formula = n.formula.trim().trim_start_matches('=');
                gridcraft_engine::formula::parse(formula)
                    .ok()
                    .and_then(|expr| {
                        expr.references()
                            .into_iter()
                            .find_map(|r| r.sheet_name())
                            .and_then(|name| wb.sheet_index(name))
                            .filter(|&i| wb.sheet(i).is_some_and(|s| s.visibility == Visibility::Visible))
                    })
                    .or(Some(first_visible))
            }
        };
        if let Some(i) = sheet {
            names_by_sheet[i].push(n.name.clone());
        }
    }
    let mut rows = Vec::new();
    for si in visible {
        let Some(sh) = wb.sheet(si) else { continue };
        rows.push(NavRow { label: sh.name.clone(), depth: 0, sheet: si, action: NavAction::Sheet { sheet: si } });
        for t in &sh.tables {
            rows.push(NavRow { label: t.name.clone(), depth: 1, sheet: si, action: NavAction::Range { sheet: si, range: t.range.a1() } });
        }
        for p in &sh.pivots {
            rows.push(NavRow {
                label: p.name.clone(),
                depth: 1,
                sheet: si,
                action: NavAction::Range { sheet: si, range: p.last_range.map(|r| r.a1()).unwrap_or_else(|| p.anchor.a1()) },
            });
        }
        for c in &sh.charts {
            rows.push(NavRow {
                label: format!("Chart {}", c.id),
                depth: 1,
                sheet: si,
                action: NavAction::Object { sheet: si, id: c.id, anchor: c.anchor.cell },
            });
        }
        for im in &sh.images {
            rows.push(NavRow {
                label: format!("Picture {}", im.id),
                depth: 1,
                sheet: si,
                action: NavAction::Object { sheet: si, id: im.id, anchor: im.anchor.cell },
            });
        }
        for sp in &sh.shapes {
            rows.push(NavRow {
                label: format!("{:?} {}", sp.kind, sp.id),
                depth: 1,
                sheet: si,
                action: NavAction::Object { sheet: si, id: sp.id, anchor: sp.anchor.cell },
            });
        }
        for name in &names_by_sheet[si] {
            rows.push(NavRow { label: name.clone(), depth: 1, sheet: si, action: NavAction::Name { sheet: si, name: name.clone() } });
        }
    }
    rows
}

/// Goes to a Navigation pane entry through the existing commands: a sheet activates, a range or
/// name selects its cells, and an object's anchor cell scrolls into view as the object is selected.
fn navigation_go(app: &mut SheetApp, action: NavAction) {
    match action {
        NavAction::Sheet { sheet } => {
            app.run_or_alert("sheet.activate", json!({"sheet": sheet}));
            app.clear_object_selection();
        }
        NavAction::Range { sheet, range } => {
            app.run_or_alert("selection.set", json!({"sheet": sheet, "range": range}));
            app.clear_object_selection();
            app.grid.ensure_visible = true;
        }
        NavAction::Name { sheet, name } => {
            app.run_or_alert("sheet.activate", json!({"sheet": sheet}));
            app.run_or_alert("edit.goTo", json!({"reference": name}));
            app.clear_object_selection();
            app.grid.ensure_visible = true;
        }
        NavAction::Object { sheet, id, anchor } => {
            app.run_or_alert("selection.set", json!({"sheet": sheet, "range": anchor.a1()}));
            app.grid.ensure_visible = true;
            app.select_object_id(Some(id));
        }
    }
}

/// Draws the chart format pane: title, type, legend, elements/axis titles, series colors, palettes/layouts and size.
fn format_chart(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_chart() else {
        ui.label(egui::RichText::new("Select a chart to format it.").italics());
        return;
    };
    let Some(chart) = app.session.active().and_then(|d| d.wb.active().and_then(|s| s.charts.iter().find(|c| c.id == id).cloned())) else {
        ui.label("The chart no longer exists.");
        return;
    };
    let theme = app.session.active().map(|d| d.wb.theme.clone()).unwrap_or_default();
    let lang = crate::i18n::current(ui.ctx());
    ui.collapsing("Chart Title", |ui| {
        let field = egui::Id::unique(("gridcraft.chart_title", id));
        if let Some(title) = crate::widgets::committed_text(ui, field, chart.title.as_deref().unwrap_or(""), None) {
            app.run_or_alert("chart.set", json!({"chart": id, "title": title}));
        }
    });
    ui.collapsing("Chart Type", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (l, k, s) in [
                ("Column", "column", ""),
                ("Stacked Column", "column", "stacked"),
                ("100% Stacked Column", "column", "stacked100"),
                ("Bar", "bar", ""),
                ("Stacked Bar", "bar", "stacked"),
                ("100% Stacked Bar", "bar", "stacked100"),
                ("Line", "line", "markers"),
                ("Stacked Line", "line", "stacked"),
                ("100% Stacked Line", "line", "stacked100"),
                ("100% Stacked Line with Markers", "line", "stacked100Markers"),
                ("Area", "area", ""),
                ("Stacked Area", "area", "stacked"),
                ("100% Stacked Area", "area", "stacked100"),
                ("Pie", "pie", ""),
                ("Doughnut", "doughnut", ""),
                ("Scatter", "scatter", ""),
                ("Radar", "radar", ""),
                ("Pareto", "pareto", ""),
            ] {
                let cur = chart.kind == gridcraft_engine::cmd::insert::chart_kind(k, s);
                if ui.selectable_label(cur, l).clicked() {
                    app.run_or_alert("chart.set", json!({"chart": id, "type": k, "subtype": s}));
                }
            }
        });
        if matches!(chart.kind, gridcraft_chart::ChartKind::Pie | gridcraft_chart::ChartKind::Doughnut) {
            let draft = egui::Id::unique(("gridcraft.chart_first_slice_draft", id));
            let current = u32::from(chart.first_slice_angle);
            if let Some(angle) = chart_slider(ui, draft, current, 0..=359, lang.tr("First slice angle")) {
                app.run_or_alert("chart.set", json!({"chart": id, "firstSliceAngle": angle}));
            }
        }
        if chart.kind == gridcraft_chart::ChartKind::Doughnut {
            let draft = egui::Id::unique(("gridcraft.chart_hole_size_draft", id));
            let current = u32::from(chart.hole_size);
            if let Some(hole) = chart_slider(ui, draft, current, 10..=90, lang.tr("Doughnut hole size")) {
                app.run_or_alert("chart.set", json!({"chart": id, "holeSize": hole}));
            }
        }
    });
    ui.collapsing("Legend", |ui| {
        ui.horizontal(|ui| {
            for (l, v) in [("None", "none"), ("Bottom", "bottom"), ("Top", "top"), ("Left", "left"), ("Right", "right")] {
                let cur = format!("{:?}", chart.legend).eq_ignore_ascii_case(v);
                if ui.selectable_label(cur, l).clicked() {
                    app.run_or_alert("chart.set", json!({"chart": id, "legend": v}));
                }
            }
        });
    });
    ui.collapsing("Elements", |ui| {
        let mut dl = chart.data_labels;
        if ui.checkbox(&mut dl, "Data Labels").changed() {
            app.run_or_alert("chart.set", json!({"chart": id, "dataLabels": dl}));
        }
        let mut gl = chart.gridlines;
        if ui.checkbox(&mut gl, "Gridlines").changed() {
            app.run_or_alert("chart.set", json!({"chart": id, "gridlines": gl}));
        }
        ui.horizontal(|ui| {
            ui.label("Horizontal axis title:");
            let field = egui::Id::unique(("gridcraft.chart_x_title", id));
            if let Some(xt) = crate::widgets::committed_text(ui, field, chart.x_title.as_deref().unwrap_or(""), None) {
                app.run_or_alert("chart.set", json!({"chart": id, "xTitle": if xt.is_empty() { Json::Null } else { json!(xt) }}));
            }
        });
        ui.horizontal(|ui| {
            ui.label("Vertical axis title:");
            let field = egui::Id::unique(("gridcraft.chart_y_title", id));
            if let Some(yt) = crate::widgets::committed_text(ui, field, chart.y_title.as_deref().unwrap_or(""), None) {
                app.run_or_alert("chart.set", json!({"chart": id, "yTitle": if yt.is_empty() { Json::Null } else { json!(yt) }}));
            }
        });
    });
    ui.collapsing("Data Table", |ui| {
        let supported = chart.supports_data_table();
        let mut on = chart.data_table.is_some();
        if ui.add_enabled(supported, egui::Checkbox::new(&mut on, "Show Data Table")).changed() {
            app.run_or_alert("chart.set", json!({"chart": id, "dataTable": on}));
        }
        if !supported {
            ui.label("Available for column, bar, line, area and compatible combo charts.");
        }
        if let Some(table) = &chart.data_table {
            for (label, key, mut value) in [
                ("Show Legend Keys", "dataTableKeys", table.show_keys),
                ("Horizontal Borders", "dataTableHorizontalBorder", table.horizontal_border),
                ("Vertical Borders", "dataTableVerticalBorder", table.vertical_border),
                ("Outline", "dataTableOutline", table.outline),
            ] {
                if ui.checkbox(&mut value, label).changed() {
                    app.run_or_alert("chart.set", json!({"chart": id, key: value}));
                }
            }
        }
    });
    ui.collapsing("Series", |ui| {
        let data = app.session.active().map(|d| gridcraft_chart::resolve(&d.wb, d.wb.active_sheet(), &chart));
        for (i, s) in chart.series.iter().enumerate() {
            let name = data.as_ref().and_then(|d| d.series.get(i)).map(|x| x.name.clone()).unwrap_or_else(|| format!("Series {}", i + 1));
            let col =
                data.as_ref().and_then(|d| d.series.get(i)).map(|x| Color32::from_rgb(x.color[0], x.color[1], x.color[2])).unwrap_or(Color32::GRAY);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 2.0, col);
                ui.label(&name);
                ui.label(egui::RichText::new(&s.values).small().color(crate::theme::Tokens::get(ui.ctx()).text_dim));
                ui.menu_button("Fill…", |ui| {
                    if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "Automatic") {
                        app.run_or_alert(
                            "chart.formatSelection",
                            json!({"chart": id, "series": i, "color": if c == "none" { Json::Null } else { json!(c) }}),
                        );
                        ui.close();
                    }
                });
            });
        }
    });
    ui.collapsing("Colors & Layout", |ui| {
        ui.horizontal_wrapped(|ui| {
            for p in ["colorful", "monochrome", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6"] {
                if ui.button(p).clicked() {
                    app.run_or_alert("chart.changeColors", json!({"chart": id, "palette": p}));
                }
            }
        });
        ui.horizontal(|ui| {
            for n in 1..=6 {
                if ui.button(format!("Layout {n}")).clicked() {
                    app.run_or_alert("chart.quickLayout", json!({"chart": id, "layout": n}));
                }
            }
        });
    });
    ui.collapsing("Text", |ui| {
        let mut fill = None;
        ui.menu_button("Text Fill", |ui| {
            if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "Automatic") {
                fill = Some(c);
                ui.close();
            }
        });
        if let Some(c) = fill {
            let value = if c == "none" { json!("none") } else { json!(c) };
            app.run_or_alert("chart.set", json!({"chart": id, "textColor": value}));
        }
        let mut outline = None;
        ui.menu_button("Text Outline", |ui| {
            if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "No Outline") {
                outline = Some(c);
                ui.close();
            }
        });
        if let Some(c) = outline {
            let value = if c == "none" { json!("none") } else { json!(c) };
            app.run_or_alert("chart.set", json!({"chart": id, "textOutline": value}));
        }
        let mut shadow = chart.look.text_shadow_color.is_some();
        if ui.checkbox(&mut shadow, "Text Shadow").changed() {
            let value = if shadow { json!("#808080") } else { json!(false) };
            app.run_or_alert("chart.set", json!({"chart": id, "textShadow": value}));
        }
        let size = chart.look.text_size_pt.unwrap_or(14.0);
        if let Some(sz) = shape_slider(ui, egui::Id::unique(("chart_text_size", id)), size, 4.0..=size.max(200.0), 1.0, "Text size") {
            app.run_or_alert("chart.set", json!({"chart": id, "textSize": sz}));
        }
        let mut bold = chart.look.text_bold;
        if ui.checkbox(&mut bold, "Bold").changed() {
            app.run_or_alert("chart.set", json!({"chart": id, "textBold": bold}));
        }
    });
    ui.collapsing("Size", |ui| {
        // Keep the value being typed or dragged between frames; reloading it from the chart every frame threw the edit away.
        let draft = egui::Id::unique(("gridcraft.chart_size_draft", id));
        let current = (chart.anchor.width, chart.anchor.height);
        let (mut w, mut h) = ui.data_mut(|d| d.get_temp::<(f32, f32)>(draft)).unwrap_or(current);
        // A file can make a chart larger than the 4,000 points a field otherwise reaches. The
        // range keeps such a size, so the field shows it instead of clamping it to 4,000.
        let range = |v: f32| 40.0..=v.max(4000.0);
        let a = ui.add(egui::DragValue::new(&mut w).prefix("Width ").range(range(current.0)));
        let b = ui.add(egui::DragValue::new(&mut h).prefix("Height ").range(range(current.1)));
        if a.drag_stopped() || a.lost_focus() || b.drag_stopped() || b.lost_focus() {
            ui.data_mut(|d| d.remove::<(f32, f32)>(draft));
            if !crate::framework::escape_pressed(ui.ctx()) {
                // Only an edited dimension is sent: the other keeps what the chart has, however
                // large a file made it.
                let mut params = serde_json::Map::new();
                params.insert("chart".into(), json!(id));
                if w != current.0 {
                    params.insert("width".into(), json!(w));
                }
                if h != current.1 {
                    params.insert("height".into(), json!(h));
                }
                if params.len() > 1 {
                    app.run_or_alert("chart.set", Json::Object(params));
                }
            }
        } else if a.dragged() || a.has_focus() || b.dragged() || b.has_focus() {
            ui.data_mut(|d| d.insert_temp(draft, (w, h)));
        } else {
            ui.data_mut(|d| d.remove::<(f32, f32)>(draft));
        }
    });
}

/// A chart slider that keeps the value being dragged in a per-chart draft and submits it once
/// through `chart.set` when the interaction ends, like the Size controls. Escape cancels, and a
/// value the chart already has is not sent again.
fn chart_slider(ui: &mut Ui, draft: egui::Id, value: u32, range: std::ops::RangeInclusive<u32>, label: &str) -> Option<u32> {
    let mut current = ui.data_mut(|d| d.get_temp::<u32>(draft)).unwrap_or(value);
    let r = ui.add(egui::Slider::new(&mut current, range).text(label));
    if r.drag_stopped() || r.clicked() || r.lost_focus() {
        ui.data_mut(|d| d.remove::<u32>(draft));
        if crate::framework::escape_pressed(ui.ctx()) || current == value { None } else { Some(current) }
    } else if r.dragged() || r.has_focus() {
        ui.data_mut(|d| d.insert_temp(draft, current));
        None
    } else {
        ui.data_mut(|d| d.remove::<u32>(draft));
        None
    }
}

/// The Format Shape pane: the selected shape's fill, outline, shadow and size, and for a shape that
/// holds text its text colour, outline, shadow, size, bold and italic. Every control runs a command.
fn format_shape(app: &mut SheetApp, ui: &mut Ui) {
    let Some(obj) = app.selected_object.filter(|o| o.kind == ObjKind::Shape) else {
        ui.label(egui::RichText::new("Select a shape to format it.").italics());
        return;
    };
    let Some(shape) = app.session.active().and_then(|d| d.wb.active().and_then(|s| s.shapes.iter().find(|x| x.id == obj.id).cloned())) else {
        ui.label(egui::RichText::new("The shape no longer exists.").italics());
        return;
    };
    let theme = app.session.active().map(|d| d.wb.theme.clone()).unwrap_or_default();
    let has_text = shape_has_text(shape.kind);
    if app.grid.format_shape_text && has_text {
        text_part(app, ui, &shape, &theme);
        ui.separator();
        shape_part(app, ui, &shape, &theme);
    } else {
        shape_part(app, ui, &shape, &theme);
        if has_text {
            ui.separator();
            text_part(app, ui, &shape, &theme);
        }
    }
}

fn shape_has_text(kind: ShapeKind) -> bool {
    !matches!(kind, ShapeKind::Line | ShapeKind::Arrow | ShapeKind::Ink | ShapeKind::Icon | ShapeKind::Equation)
}

/// The Format Shape pane's shape settings: fill, outline, shadow, width, height and rotation.
fn shape_part(app: &mut SheetApp, ui: &mut Ui, shape: &Shape, theme: &gridcraft_engine::model::Theme) {
    let id = shape.id;
    ui.label(egui::RichText::new("Shape").strong());
    let mut fill = None;
    ui.menu_button("Fill", |ui| {
        if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "No Fill") {
            fill = Some(c);
            ui.close();
        }
    });
    if let Some(c) = fill {
        app.run_or_alert("shape.format", json!({"id": id, "fill": c}));
    }
    let mut line = None;
    ui.menu_button("Outline", |ui| {
        if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "No Outline") {
            line = Some(c);
            ui.close();
        }
    });
    if let Some(c) = line {
        app.run_or_alert("shape.format", json!({"id": id, "line": c}));
    }
    let width = shape.format.line_width_pt.unwrap_or(0.75) as f32;
    if let Some(w) = shape_slider(ui, egui::Id::unique(("shape_outline_width", id)), width, 0.0..=width.max(20.0), 0.1, "Outline width") {
        app.run_or_alert("shape.format", json!({"id": id, "lineWidth": w}));
    }
    let mut shadow = shape.format.shadow.is_some();
    if ui.checkbox(&mut shadow, "Shadow").changed() {
        let value = if shadow { json!("#808080") } else { json!(false) };
        app.run_or_alert("shape.format", json!({"id": id, "shadow": value}));
    }
    let draft = egui::Id::unique(("shape_size_draft", id));
    let current = (shape.anchor.width, shape.anchor.height);
    let (mut w, mut h) = ui.data_mut(|d| d.get_temp::<(f32, f32)>(draft)).unwrap_or(current);
    let a = ui.add(egui::DragValue::new(&mut w).prefix("Width ").range(1.0..=current.0.max(4000.0)));
    let b = ui.add(egui::DragValue::new(&mut h).prefix("Height ").range(0.0..=current.1.max(4000.0)));
    if a.drag_stopped() || a.lost_focus() || b.drag_stopped() || b.lost_focus() {
        ui.data_mut(|d| d.remove::<(f32, f32)>(draft));
        if !crate::framework::escape_pressed(ui.ctx()) {
            let mut params = serde_json::Map::new();
            params.insert("kind".into(), json!("shape"));
            params.insert("id".into(), json!(id));
            if w != current.0 {
                params.insert("width".into(), json!(w));
            }
            if h != current.1 {
                params.insert("height".into(), json!(h));
            }
            if params.len() > 2 {
                app.run_or_alert("object.move", Json::Object(params));
            }
        }
    } else if a.dragged() || a.has_focus() || b.dragged() || b.has_focus() {
        ui.data_mut(|d| d.insert_temp(draft, (w, h)));
    } else {
        ui.data_mut(|d| d.remove::<(f32, f32)>(draft));
    }
    if shape.kind != gridcraft_engine::model::ShapeKind::Ink {
        let rotation = shape.rotation;
        if let Some(r) = shape_slider(ui, egui::Id::unique(("shape_rotation", id)), rotation, 0.0..=rotation.max(359.0), 1.0, "Rotation") {
            app.run_or_alert("object.move", json!({"kind": "shape", "id": id, "rotation": r}));
        }
    }
}

/// The Format Shape pane's text settings: text fill, outline, shadow, size, bold and italic.
fn text_part(app: &mut SheetApp, ui: &mut Ui, shape: &Shape, theme: &gridcraft_engine::model::Theme) {
    let id = shape.id;
    ui.label(egui::RichText::new("Text").strong());
    let mut text_fill = None;
    ui.menu_button("Text Fill", |ui| {
        if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "Automatic") {
            text_fill = Some(c);
            ui.close();
        }
    });
    if let Some(c) = text_fill {
        let fill = if c == "none" { "#000000".to_string() } else { c };
        app.run_or_alert("wordArt.set", json!({"id": id, "fill": fill}));
    }
    let mut text_outline = None;
    ui.menu_button("Text Outline", |ui| {
        if let Some(c) = crate::widgets::color_palette_fixed(ui, &theme.colors, "No Outline") {
            text_outline = Some(c);
            ui.close();
        }
    });
    if let Some(c) = text_outline {
        let outline = if c == "none" { json!(false) } else { json!(c) };
        app.run_or_alert("wordArt.set", json!({"id": id, "outline": outline}));
    }
    let mut text_shadow = shape.format.text_shadow.is_some();
    if ui.checkbox(&mut text_shadow, "Text Shadow").changed() {
        let value = if text_shadow { json!("#808080") } else { json!(false) };
        app.run_or_alert("wordArt.set", json!({"id": id, "shadow": value}));
    }
    let size = shape.format.font_size.unwrap_or(14.0);
    if let Some(sz) = shape_slider(ui, egui::Id::unique(("shape_text_size", id)), size, 4.0..=size.max(200.0), 1.0, "Text size") {
        app.run_or_alert("wordArt.set", json!({"id": id, "fontSize": sz}));
    }
    let mut bold = shape.format.bold;
    if ui.checkbox(&mut bold, "Bold").changed() {
        app.run_or_alert("wordArt.set", json!({"id": id, "bold": bold}));
    }
    let mut italic = shape.format.italic;
    if ui.checkbox(&mut italic, "Italic").changed() {
        app.run_or_alert("wordArt.set", json!({"id": id, "italic": italic}));
    }
}

/// A Format Shape slider that keeps a dragged value in temp storage and sends it once when the
/// interaction ends, like `chart_slider`.
fn shape_slider(ui: &mut Ui, draft: egui::Id, value: f32, range: std::ops::RangeInclusive<f32>, step: f64, label: &str) -> Option<f32> {
    let mut current = ui.data_mut(|d| d.get_temp::<f32>(draft)).unwrap_or(value);
    let r = ui.add(egui::Slider::new(&mut current, range).step_by(step).text(label));
    if r.drag_stopped() || r.clicked() || r.lost_focus() {
        ui.data_mut(|d| d.remove::<f32>(draft));
        if crate::framework::escape_pressed(ui.ctx()) || (current - value).abs() < 1e-4 { None } else { Some(current) }
    } else if r.dragged() || r.has_focus() {
        ui.data_mut(|d| d.insert_temp(draft, current));
        None
    } else {
        ui.data_mut(|d| d.remove::<f32>(draft));
        None
    }
}
