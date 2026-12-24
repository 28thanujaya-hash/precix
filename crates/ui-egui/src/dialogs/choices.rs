//! The boxes that ribbon buttons open when their command needs a choice first: short forms, and
//! lists where one click picks an entry.

use serde_json::{Value as Json, json};

use super::{Dialog, Field};
use crate::SheetApp;
use gridcraft_engine::model::{PivotFunc, PivotShowAs, PivotTable};

/// Entries of a list box live in `Dialog::result` as `[{label, steps: [[command, params], …]}]`.
pub(super) const LIST_DIALOGS: [&str; 4] = ["moveChart", "recommendedPivots", "pivotValueField", "queries"];

/// Opens the box `name`, or returns `None` when there is nothing to choose (a message says why).
pub(super) fn open(app: &mut SheetApp, name: &str, params: &Json) -> Option<Dialog> {
    use Field::{Check, Choice, Note, Ref, Text};
    let active = app.session.active().map(|d| d.selection.active.a1()).unwrap_or_default();
    Some(match name {
        "consolidate" => Dialog::form(
            "consolidate",
            "Consolidate",
            "data.consolidate",
            vec![
                Choice {
                    key: "function",
                    label: "Function",
                    options: vec![("sum", "Sum"), ("count", "Count"), ("average", "Average"), ("max", "Max"), ("min", "Min"), ("product", "Product")],
                },
                Ref { key: "sources", label: "Ranges to combine:" },
                Note("Put ; between ranges, for example Sheet1!A1:C9; Sheet2!A1:C9".into()),
                Text { key: "destination", label: "Put the result at:" },
                Check { key: "topRow", label: "Labels in the top row" },
                Check { key: "leftColumn", label: "Labels in the left column" },
            ],
            json!({"function": "sum", "sources": "", "destination": active, "topRow": true, "leftColumn": true}),
        ),
        "workbookProperties" => {
            let props = app.session.active().map(|d| d.wb.props.clone()).unwrap_or_default();
            Dialog::form(
                "workbookProperties",
                "Workbook Properties",
                "file.properties",
                vec![
                    Text { key: "title", label: "Title:" },
                    Text { key: "subject", label: "Subject:" },
                    Text { key: "author", label: "Author:" },
                    Text { key: "company", label: "Company:" },
                    Text { key: "keywords", label: "Keywords:" },
                    Text { key: "description", label: "Description:" },
                ],
                json!({"title": props.title, "subject": props.subject, "author": props.author, "company": props.company,
                    "keywords": props.keywords, "description": props.description}),
            )
        }
        "slicerCaption" => {
            let id = app.selected_object.map(|o| o.id)?;
            let caption = app.session.active()?.wb.active()?.slicers.iter().find(|s| s.id == id)?.caption.clone();
            Dialog::form(
                "slicerCaption",
                "Slicer Caption",
                "slicer.set",
                vec![Text { key: "caption", label: "Caption:" }],
                json!({"slicer": id, "caption": caption}),
            )
        }
        "pivotSource" => {
            let pivot = active_pivot(app)?;
            Dialog::form(
                "pivotSource",
                "Change PivotTable Data Source",
                "pivot.changeSource",
                vec![Ref { key: "source", label: "Table or range:" }],
                json!({"pivot": pivot.name, "source": pivot.source}),
            )
        }
        "altText" => {
            if let Some(id) = app.selected_chart() {
                let alt = app.session.active()?.wb.active()?.charts.iter().find(|c| c.id == id)?.look.alt_text.clone();
                Dialog::form(
                    "altText",
                    "Alt Text",
                    "object.altText",
                    vec![Text { key: "text", label: "Describe this chart for someone who cannot see it:" }],
                    json!({"kind": "chart", "id": id, "text": alt}),
                )
            } else {
                let id = app.selected_object.filter(|o| o.kind == gridcraft_engine::model::ObjKind::Image)?.id;
                let alt = app.session.active()?.wb.active()?.images.iter().find(|i| i.id == id)?.alt.clone();
                Dialog::form(
                    "altText",
                    "Alt Text",
                    "object.altText",
                    vec![Text { key: "text", label: "Describe this picture for someone who cannot see it:" }],
                    json!({"id": id, "text": alt}),
                )
            }
        }
        "pivotMove" => {
            let pivot = active_pivot(app)?;
            Dialog::form(
                "pivotMove",
                "Move PivotTable",
                "pivot.move",
                vec![Ref { key: "to", label: "Location:" }],
                json!({"pivot": pivot.name, "to": pivot.anchor.a1()}),
            )
        }
        "pivotName" => {
            let pivot = active_pivot(app)?;
            Dialog::form(
                "pivotName",
                "PivotTable Name",
                "pivot.rename",
                vec![Text { key: "name", label: "PivotTable Name:" }],
                json!({"pivot": pivot.name, "name": pivot.name}),
            )
        }
        "pivotOptions" => {
            let pivot = active_pivot(app)?;
            Dialog::form(
                "pivotOptions",
                "PivotTable Options",
                "pivot.options",
                vec![Check { key: "enableShowDetails", label: "Enable show details" }],
                json!({"pivot": pivot.name, "enableShowDetails": pivot.enable_show_details}),
            )
        }
        // Field Settings: the settings of a value field; with several, the list asks which one.
        "pivotValueField" => {
            let pivot = active_pivot(app)?;
            let index = params.get("index").and_then(Json::as_u64).and_then(|i| usize::try_from(i).ok());
            match (index, pivot.values.len()) {
                (Some(i), _) => value_field_form(&pivot, i)?,
                (None, 0) => {
                    app.message = Some(("Field Settings".into(), "Add a field to Values first.".into()));
                    return None;
                }
                (None, 1) => value_field_form(&pivot, 0)?,
                (None, _) => {
                    let rows = pivot.values.iter().enumerate().map(|(i, v)| item(&v.name, &[("dialog:pivotValueField", json!({"index": i}))]));
                    list("pivotValueField", "Field Settings", rows.collect())
                }
            }
        }
        "moveChart" => {
            let chart = app.selected_chart()?;
            let d = app.session.active()?;
            let here = d.wb.active_sheet();
            let rows: Vec<Json> =
                d.wb.sheets
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != here)
                    .map(|(_, s)| {
                        item(&s.name, &[("chart.move", json!({"chart": chart, "sheet": s.name})), ("sheet.activate", json!({"sheet": s.name}))])
                    })
                    .collect();
            if rows.is_empty() {
                app.message = Some(("Move Chart".into(), "Add another sheet first. Then the chart can move to it.".into()));
                return None;
            }
            list("moveChart", "Move Chart", rows)
        }
        "recommendedPivots" => {
            let with_chart = params.get("chart").and_then(Json::as_bool) == Some(true);
            let found = match app.run("insert.recommendedPivotTables", json!({})) {
                Ok(r) => r,
                Err(e) => {
                    app.alert(e);
                    return None;
                }
            };
            let rows: Vec<Json> = found["suggestions"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| {
                    let mut steps = vec![("insert.recommendedPivotTables", json!({"apply": s["index"], "source": found["source"]}))];
                    if with_chart {
                        steps.push(("insert.pivotChart", json!({})));
                    }
                    Some(item(s["title"].as_str()?, &steps))
                })
                .collect();
            let title = if with_chart { "PivotChart" } else { "Recommended PivotTables" };
            if rows.is_empty() {
                app.message = Some((title.into(), "Select a cell in a list that has headings and numbers, then try again.".into()));
                return None;
            }
            list("recommendedPivots", title, rows)
        }
        "queries" => {
            let d = app.session.active()?;
            let rows: Vec<Json> =
                d.wb.sheets
                    .iter()
                    .flat_map(|s| s.tables.iter().map(move |t| (s, t)))
                    .map(|(s, t)| {
                        let range = t.range.a1();
                        let label = format!("{}   {}!{range}", t.name, s.name);
                        item(&label, &[("sheet.activate", json!({"sheet": s.name})), ("selection.set", json!({"range": range}))])
                    })
                    .collect();
            if rows.is_empty() {
                app.message = Some(("Queries & Connections".into(), "This workbook has no tables or imported data yet.".into()));
                return None;
            }
            list("queries", "Queries & Connections", rows)
        }
        "existingConnections" => Dialog::custom("existingConnections", "Existing Connections", json!({})),
        "customViews" => Dialog::custom("customViews", "Custom Views", json!({"name": ""})),
        _ => return None,
    })
}

/// Data › Existing Connections: the workbook's imported tables with where each one is, and
/// buttons to go to it or refresh it from its source file.
pub(super) fn existing_connections(app: &mut SheetApp, ui: &mut egui::Ui, open: &mut bool) {
    let lang = app.ui.language;
    let rows = app.run("data.queriesConnections", json!({})).unwrap_or_default();
    // Only tables imported from a file are connections; plain worksheet tables are not listed.
    let rows: Vec<Json> =
        rows.as_array().into_iter().flatten().filter(|row| row["sourcePath"].as_str().is_some_and(|p| !p.is_empty())).cloned().collect();
    if rows.is_empty() {
        ui.label(lang.tr("This workbook has no imported sources yet."));
        return;
    }
    let mut go_to: Option<(String, String)> = None;
    let mut refresh: Option<String> = None;
    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
        for row in rows {
            let name = row["name"].as_str().unwrap_or("").to_string();
            let sheet = row["sheet"].as_str().unwrap_or("").to_string();
            let range = row["range"].as_str().unwrap_or("").to_string();
            let has_source = row["sourcePath"].as_str().is_some_and(|p| !p.is_empty());
            ui.horizontal(|ui| {
                ui.label(&name);
                ui.label(format!("{sheet}!{range}"));
                if ui.button(lang.tr("Go To")).clicked() {
                    go_to = Some((sheet.clone(), range.clone()));
                }
                let button = ui.add_enabled(has_source, egui::Button::new(lang.tr("Refresh")));
                let button = if has_source { button } else { button.on_disabled_hover_text(lang.tr("This table has no source file to refresh.")) };
                if button.clicked() {
                    refresh = Some(name.clone());
                }
            });
        }
    });
    if let Some((sheet, range)) = go_to {
        if let Err(e) = app.run("sheet.activate", json!({"sheet": sheet})) {
            app.alert(e);
        } else if let Err(e) = app.run("selection.set", json!({"range": range})) {
            app.alert(e);
        } else {
            *open = false;
        }
    }
    if let Some(table) = refresh {
        app.run_or_alert("table.refresh", json!({"table": table}));
    }
}

/// The PivotTable of the active cell. With none there, a message says so.
fn active_pivot(app: &mut SheetApp) -> Option<PivotTable> {
    let found = app.session.active().and_then(|d| {
        let cell = d.selection.active;
        d.wb.active()?.pivots.iter().find(|p| p.last_range.is_some_and(|r| r.contains(cell))).cloned()
    });
    if found.is_none() {
        app.message = Some(("PivotTable".into(), "Select a cell in a PivotTable first.".into()));
    }
    found
}

fn value_field_form(pivot: &PivotTable, index: usize) -> Option<Dialog> {
    use Field::{Choice, Text};
    let field = pivot.values.get(index)?;
    let func = match field.func {
        PivotFunc::Sum => "sum",
        PivotFunc::Count => "count",
        PivotFunc::Average => "average",
        PivotFunc::Max => "max",
        PivotFunc::Min => "min",
        PivotFunc::Product => "product",
        PivotFunc::CountNumbers => "countNumbers",
        PivotFunc::DistinctCount => "distinctCount",
        PivotFunc::StdDev => "stdDev",
        PivotFunc::StdDevP => "stdDevP",
        PivotFunc::Var => "var",
        PivotFunc::VarP => "varP",
    };
    let show = match field.show_as {
        PivotShowAs::Normal => "normal",
        PivotShowAs::PercentOfGrandTotal => "percentOfGrandTotal",
        PivotShowAs::PercentOfColumnTotal => "percentOfColumnTotal",
        PivotShowAs::PercentOfRowTotal => "percentOfRowTotal",
        PivotShowAs::RunningTotal => "runningTotal",
        PivotShowAs::Rank => "rank",
    };
    Some(Dialog::form(
        "pivotValueField",
        "Value Field Settings",
        "pivot.valueSettings",
        vec![
            Text { key: "name", label: "Custom name:" },
            Choice {
                key: "func",
                label: "Summarize by",
                options: vec![
                    ("sum", "Sum"),
                    ("count", "Count"),
                    ("average", "Average"),
                    ("max", "Max"),
                    ("min", "Min"),
                    ("product", "Product"),
                    ("countNumbers", "Count Numbers"),
                    ("distinctCount", "Distinct Count"),
                    ("stdDev", "StdDev"),
                    ("stdDevP", "StdDevp"),
                    ("var", "Var"),
                    ("varP", "Varp"),
                ],
            },
            Choice {
                key: "showAs",
                label: "Show values as",
                options: vec![
                    ("normal", "No Calculation"),
                    ("percentOfGrandTotal", "% of Grand Total"),
                    ("percentOfColumnTotal", "% of Column Total"),
                    ("percentOfRowTotal", "% of Row Total"),
                    ("runningTotal", "Running Total"),
                    ("rank", "Rank"),
                ],
            },
        ],
        json!({"pivot": pivot.name, "index": index, "name": field.name, "func": func, "showAs": show}),
    ))
}

fn item(label: &str, steps: &[(&str, Json)]) -> Json {
    json!({"label": label, "steps": steps.iter().map(|(id, p)| json!([id, p])).collect::<Vec<_>>()})
}

fn list(name: &str, title: &str, rows: Vec<Json>) -> Dialog {
    let mut d = Dialog::custom(name, title, json!({}));
    d.result = Some(Json::Array(rows));
    d
}

/// Draws a list box: a click runs the entry's commands in order, stopping at the first error.
pub(super) fn list_body(app: &mut SheetApp, ui: &mut egui::Ui, d: &Dialog, open: &mut bool) {
    let mut picked = None;
    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
        for row in d.result.iter().filter_map(Json::as_array).flatten() {
            let label = row["label"].as_str().unwrap_or_default();
            if ui.add(egui::Button::new(label).min_size(egui::vec2(330.0, 26.0))).clicked() {
                picked = row["steps"].as_array().cloned();
            }
        }
    });
    if let Some(steps) = picked {
        *open = false;
        for step in steps {
            let id = step[0].as_str().unwrap_or_default();
            if let Some(dialog) = id.strip_prefix("dialog:") {
                app.open_dialog(dialog, step[1].clone());
            } else if let Err(e) = app.run(id, step[1].clone()) {
                app.alert(e);
                return;
            }
        }
    }
}

/// View › Custom Views: the saved views, with Show and Delete, and a box to save this one.
pub(super) fn custom_views(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog, open: &mut bool) {
    let lang = app.ui.language;
    let views = app.run("view.customViews", json!({})).unwrap_or_default();
    let names: Vec<String> = views.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    if names.is_empty() {
        ui.label(lang.tr("No saved views yet."));
    }
    for name in names {
        ui.horizontal(|ui| {
            if ui.button(lang.tr("Show")).clicked() {
                app.run_or_alert("view.customViews", json!({"show": name}));
                *open = false;
            }
            if ui.button(lang.tr("Delete")).clicked() {
                app.run_or_alert("view.customViews", json!({"delete": name}));
            }
            ui.label(&name);
        });
    }
    ui.separator();
    let label = ui.label(lang.tr("Name for a new view:"));
    let mut name = d.values.get("name").and_then(Json::as_str).unwrap_or_default().to_string();
    if ui.text_edit_singleline(&mut name).labelled_by(label.id).changed() {
        d.set_value("name", json!(name));
    }
    let typed = name.trim().to_string();
    if ui.add_enabled(!typed.is_empty(), egui::Button::new(lang.tr("Add"))).clicked() {
        app.run_or_alert("view.customViews", json!({"save": typed}));
        d.set_value("name", json!(""));
    }
}
