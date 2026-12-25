use super::{CellRef, EngineError, Json, RangeRef, Result, Session, TableColumn, TotalsFn, Value, bad, edit, json, ok, str_param, target_range};
use gridcraft_model::{Cell, Formula, Workbook};

pub(super) fn table_resize(s: &mut Session, p: &Json) -> Result<Json> {
    let r = str_param(p, "range").and_then(RangeRef::parse).ok_or_else(|| bad("table.resize", "missing `range`"))?;
    let d = s.doc()?;
    let si = d.wb.active_sheet();
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let ti = match str_param(p, "table") {
        Some(n) => sh.tables.iter().position(|t| t.name.eq_ignore_ascii_case(n)),
        None => sh.tables.iter().position(|t| t.range.contains(d.selection.active)),
    }
    .ok_or_else(|| bad("table.resize", "select a cell in a table"))?;
    edit(s, |cx| {
        let wb = &cx.wb;
        let sheet = wb.sheet(si).ok_or(EngineError::NoDocument)?;
        let t = sheet.tables.get(ti).ok_or_else(|| bad("table", "gone"))?;
        if r.start.row != t.range.start.row || !r.intersects(&t.range) {
            return Err(EngineError::Other(
                "The headers must remain in the same row, and the resulting table range must overlap the original table range.".into(),
            ));
        }
        // Like Excel, the new range can't take in another table, a merged area, a PivotTable or a
        // multi-cell array formula (a spill is fine: it shows #SPILL! inside the table).
        if sheet.tables.iter().enumerate().any(|(i, o)| i != ti && o.range.intersects(&r)) {
            return Err(EngineError::Other("A table can't overlap another table.".into()));
        }
        if sheet.merges.iter().any(|m| m.intersects(&r)) {
            return Err(EngineError::Other("A table can't overlap merged cells.".into()));
        }
        if sheet.pivots.iter().any(|pt| pt.last_range.unwrap_or_else(|| RangeRef::new(pt.anchor, pt.anchor)).intersects(&r)) {
            return Err(EngineError::Other("A table can't overlap a PivotTable report.".into()));
        }
        if sheet.cells.iter().any(|(_, x)| x.formula.as_ref().and_then(|f| f.array).is_some_and(|a| !a.is_single() && a.intersects(&r))) {
            return Err(EngineError::Other("Multi-cell array formulas aren't allowed in tables.".into()));
        }
        // Header text per new column (`None`: empty). Without a header row, a column that stays
        // keeps its name.
        let texts: Vec<Option<String>> = (r.start.col..=r.end.col)
            .map(|c| {
                if !t.header_row {
                    return c.checked_sub(t.range.start.col).and_then(|i| t.columns.get(i as usize)).map(|x| x.name.clone());
                }
                let at = CellRef::new(r.start.row, c);
                let v = sheet.value(at);
                let text = match v.as_text() {
                    Some(x) => x.to_string(),
                    None => crate::display::value_text(wb, sheet, at),
                };
                (!text.trim().is_empty()).then_some(text)
            })
            .collect();
        let names = resized_column_names(&texts);
        let old = t.range;
        let old_cols = t.columns.clone();
        let header_row = t.header_row;
        let mut cols = Vec::with_capacity(names.len());
        for (c, name) in (r.start.col..=r.end.col).zip(&names) {
            // A column that stays keeps its settings (totals, calculated formula): with a header
            // row it's found by name, without one by position.
            let existing = if header_row {
                // A header that was normalized into a generated name keeps the settings of the
                // column at its address, not of whichever column already has that name.
                let raw = texts.get((c - r.start.col) as usize).and_then(|x| x.as_deref());
                if c >= old.start.col && c <= old.end.col && raw != Some(name.as_str()) {
                    old_cols.get((c - old.start.col) as usize)
                } else {
                    old_cols.iter().find(|x| x.name.eq_ignore_ascii_case(name))
                }
            } else if c >= old.start.col && c <= old.end.col {
                old_cols.get((c - old.start.col) as usize)
            } else {
                None
            };
            // Query field identity follows the surviving physical column, even if its header was renamed.
            let query_field_id = c.checked_sub(old.start.col).and_then(|i| old_cols.get(i as usize)).and_then(|x| x.query_field_id);
            cols.push(match existing {
                Some(x) => TableColumn { name: name.clone(), query_field_id, ..x.clone() },
                None => TableColumn {
                    name: name.clone(),
                    totals: TotalsFn::None,
                    totals_label: None,
                    formula: None,
                    unique_name: None,
                    query_field_id,
                    xml: None,
                },
            });
        }
        let sheet = cx.sheet_mut(si)?;
        if header_row {
            // Headers hold constant text: a generated or de-duplicated name is written into its
            // cell, so the header row and the column names never disagree.
            for (c, col) in (r.start.col..=r.end.col).zip(&cols) {
                let at = CellRef::new(r.start.row, c);
                let constant_text = sheet.value(at).as_text() == Some(col.name.as_str()) && sheet.cell(at).is_some_and(|x| x.formula.is_none());
                if !constant_text {
                    let style = sheet.style_id(at);
                    sheet.set_cell(at, Cell { value: Value::text(col.name.as_str()), style, ..Default::default() });
                }
            }
        }
        let t = sheet.tables.get_mut(ti).ok_or_else(|| bad("table", "gone"))?;
        t.columns = cols;
        t.range = r;
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// Unique column names for a resized table, from each column's header text (`None` = empty), the
/// way Excel names them: a repeated header gets the lowest free suffix (`Qty`, `Qty2`, `Qty3`,
/// compared without case), and an empty header continues a `ColumnN` neighbour on its left
/// (`Column3` → `Column4`, or `Column32` when `Column4` is taken) or else takes the lowest free
/// `ColumnN`.
fn resized_column_names(texts: &[Option<String>]) -> Vec<String> {
    use std::collections::{HashMap, HashSet};
    let mut taken: HashSet<String> = HashSet::new();
    let mut next_suffix: HashMap<String, u64> = HashMap::new();
    // The lowest `ColumnN` not yet tried, so many empty headers stay linear.
    let mut lowest = 1u64;
    let mut names: Vec<String> = Vec::with_capacity(texts.len());
    let dedupe = |base: &str, taken: &HashSet<String>, next_suffix: &mut HashMap<String, u64>| {
        let k = next_suffix.entry(base.to_lowercase()).or_insert(2);
        let mut n = base.to_string();
        while taken.contains(&n.to_lowercase()) {
            n = format!("{base}{k}");
            *k = k.saturating_add(1);
        }
        n
    };
    for text in texts {
        let name = match text {
            Some(t) => dedupe(t, &taken, &mut next_suffix),
            None => {
                let left = names.last().and_then(|l| {
                    l.strip_prefix("Column")
                        .filter(|d| !d.starts_with('0') && !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
                        .and_then(|d| d.parse::<u64>().ok())
                });
                match left {
                    Some(n) => {
                        let cand = format!("Column{}", n.saturating_add(1));
                        if taken.contains(&cand.to_lowercase()) { dedupe(&format!("Column{n}"), &taken, &mut next_suffix) } else { cand }
                    }
                    None => {
                        while taken.contains(&format!("column{lowest}")) {
                            lowest = lowest.saturating_add(1);
                        }
                        format!("Column{lowest}")
                    }
                }
            }
        };
        taken.insert(name.to_lowercase());
        names.push(name);
    }
    names
}

/// Most cells (rows × columns, blanks included) Get Data imports. The rows are built densely
/// before they are written, so a few sparse records or one far-away CSV cell must not expand
/// into a rectangle of billions of slots.
const MAX_IMPORT_CELLS: u64 = 10_000_000;

fn too_many_cells() -> EngineError {
    EngineError::Other(format!("The data is too large to import ({MAX_IMPORT_CELLS} cells at most)."))
}

pub(super) fn from_csv(s: &mut Session, p: &Json) -> Result<Json> {
    let path = str_param(p, "path").map(str::to_string);
    let bytes = if let Some(t) = str_param(p, "text") {
        t.as_bytes().to_vec()
    } else if let Some(path) = path.as_deref() {
        read_source(path)?
    } else {
        s.ui_requests.push(crate::UiRequest::Dialog("open".into(), json!({})));
        return ok();
    };
    let at = paste_target(s, p)?;
    match parse_import(s, p, &bytes, at.is_some())? {
        Imported::Records(rows) => write_json_rows(s, p, path.as_deref(), at, rows),
        Imported::Csv { wb, src } => {
            if let Some((sheet, cell)) = at {
                let range = write_parsed(s, sheet, cell, &wb, src)?;
                return pasted(s, sheet, range);
            }
            let name = new_sheet(s, p)?;
            let sheet = s.doc()?.wb.active_sheet();
            write_parsed(s, sheet, CellRef::new(0, 0), &wb, src)?;
            Ok(as_table(s, name, src.height(), src.width(), path.as_deref()))
        }
    }
}

enum Imported {
    Records(Vec<Vec<Json>>),
    Csv { wb: Box<Workbook>, src: RangeRef },
}

/// Reads an imported source file, saying plainly when it is gone.
fn read_source(path: &str) -> Result<Vec<u8>> {
    crate::io::read_file(path).map_err(|e| {
        let message = e.to_string();
        if message.contains("No such file") || message.contains("cannot find") || message.contains("not found") || message.contains("os error 2") {
            EngineError::Other(format!("The file '{path}' is no longer there. It may have been moved or deleted."))
        } else {
            let detail = message.split_once(": ").map(|(_, rest)| rest).unwrap_or(&message);
            EngineError::Other(format!("Couldn't read '{path}': {detail}"))
        }
    })
}

fn parse_import(s: &Session, p: &Json, bytes: &[u8], pasted_at: bool) -> Result<Imported> {
    let delimiter = delimiter_param(p)?;
    let text = String::from_utf8_lossy(bytes);
    // A JSON array of objects is read as records, unless a separator says the text is delimited.
    // Any other text, such as a copied range whose first field is `[Draft]`, is delimited.
    if delimiter.is_none()
        && let Some(records) = json_records(&text)
    {
        let rows = json_rows(&records)?;
        return Ok(Imported::Records(rows));
    }
    // With no separator given (0) the reader picks comma, semicolon or tab by the text. Dates are
    // read as serials of the workbook they go into.
    let opts = gridcraft_xlsx::CsvOptions {
        delimiter: delimiter.unwrap_or(0),
        date_system: s.doc()?.wb.date_system,
        max_used_cells: Some(MAX_IMPORT_CELLS),
        ..Default::default()
    };
    // The cell limit is enforced while parsing, before an oversized file is stored.
    let (wb, report) = gridcraft_xlsx::read_csv_with_report(bytes, &opts).map_err(|e| match e {
        gridcraft_xlsx::IoError::TooLarge(_) => too_many_cells(),
        e => EngineError::Other(e.to_string()),
    })?;
    // Pasted at a cell, the text covers every field it has, blank ones included (all of them, for
    // text like `,`), so they clear what is under them; it must not lose records or fields past a
    // sheet's last row or column. Imported into a sheet of its own, it is its cells with data.
    let src = match (pasted_at, wb.sheet(0).and_then(|sh| sh.used_range())) {
        (true, _) if report.truncated => return Err(EngineError::Other("The text has more rows or columns than a sheet has.".into())),
        (true, _) if report.records > 0 => RangeRef::new(CellRef::new(0, 0), CellRef::new(report.records - 1, report.fields.saturating_sub(1))),
        (false, Some(used)) => used,
        _ => return Err(EngineError::Other("The file is empty.".into())),
    };
    if src.count() > MAX_IMPORT_CELLS {
        return Err(too_many_cells());
    }
    Ok(Imported::Csv { wb: Box::new(wb), src })
}

/// The `delimiter` parameter as the byte the CSV reader splits at: one character other than a
/// quote or line break. The reader reads the byte back as a character, so U+0001–U+00FF all work.
/// `None` without one.
fn delimiter_param(p: &Json) -> Result<Option<u8>> {
    let Some(d) = str_param(p, "delimiter") else { return Ok(None) };
    let mut chars = d.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if !matches!(c, '\0' | '"' | '\r' | '\n') => match u8::try_from(u32::from(c)) {
            Ok(byte) => Ok(Some(byte)),
            Err(_) => Err(EngineError::Other(format!("The separator can't be `{c}`: use a character such as , ; or |."))),
        },
        _ => Err(EngineError::Other("The separator must be one character, such as , ; or |, and not a quote or line break.".into())),
    }
}

/// Paste Data's `at`: a cell (or a range's top-left cell, as Paste takes a selection) on the sheet
/// it names (`'My Sheet'!C5`), else on the active sheet.
fn paste_target(s: &Session, p: &Json) -> Result<Option<(usize, CellRef)>> {
    let t = match p.get("at") {
        None | Some(Json::Null) => return Ok(None),
        Some(Json::String(t)) => t,
        Some(v) => return Err(bad("at", format!("invalid cell reference `{v}`"))),
    };
    let wb = &s.doc()?.wb;
    let (name, body) = crate::cmd::split_sheet(t);
    let sheet = match name {
        Some(n) => wb.sheet_index(&n).ok_or_else(|| bad("at", format!("no sheet named `{n}`")))?,
        None => wb.active_sheet(),
    };
    let cell =
        CellRef::parse(body).or_else(|| RangeRef::parse(body).map(|r| r.start)).ok_or_else(|| bad("at", format!("invalid cell reference `{t}`")))?;
    Ok(Some((sheet, cell)))
}

fn doesnt_fit() -> EngineError {
    EngineError::Other("The data doesn't fit on the sheet from that cell.".into())
}

/// The records of text that is a JSON array of objects (`[]` included); `None` for any other
/// text, which is read as delimited text.
fn json_records(text: &str) -> Option<Vec<Json>> {
    if !text.trim_start().starts_with('[') {
        return None;
    }
    serde_json::from_str::<Vec<Json>>(text).ok().filter(|arr| arr.iter().all(Json::is_object))
}

/// JSON records as rows: a header row of every key, then one row per object.
fn json_rows(arr: &[Json]) -> Result<Vec<Vec<Json>>> {
    let mut keys: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for o in arr {
        if let Some(m) = o.as_object() {
            for k in m.keys() {
                if !seen.contains(k.as_str()) {
                    // Stop collecting at the column limit.
                    if keys.len() >= gridcraft_core::MAX_COLS as usize {
                        return Err(EngineError::Other("The data has more fields than a sheet has columns.".into()));
                    }
                    seen.insert(k.as_str());
                    keys.push(k.clone());
                }
            }
        }
    }
    if arr.is_empty() {
        return Err(EngineError::Other("Nothing to import.".into()));
    }
    if arr.len() as u64 + 1 > u64::from(gridcraft_core::MAX_ROWS) {
        return Err(EngineError::Other("The data has more rows than a sheet has.".into()));
    }
    if (arr.len() as u64 + 1).saturating_mul(keys.len().max(1) as u64) > MAX_IMPORT_CELLS {
        return Err(too_many_cells());
    }
    let mut out = vec![keys.iter().map(|k| json!(k)).collect::<Vec<_>>()];
    for o in arr {
        out.push(keys.iter().map(|k| o.get(k).cloned().unwrap_or(Json::Null)).collect());
    }
    Ok(out)
}

fn write_json_rows(s: &mut Session, p: &Json, source_path: Option<&str>, at: Option<(usize, CellRef)>, rows: Vec<Vec<Json>>) -> Result<Json> {
    let h = u32::try_from(rows.len()).map_err(|_| too_many_cells())?;
    let w = u32::try_from(rows.iter().map(Vec::len).max().unwrap_or(1).max(1)).map_err(|_| too_many_cells())?;
    if let Some((sheet, cell)) = at {
        let end = cell.offset(i64::from(h) - 1, i64::from(w) - 1).ok_or_else(doesnt_fit)?;
        s.execute("range.setValues", json!({"range": cell.a1(), "sheet": sheet, "values": rows}))?;
        return pasted(s, sheet, RangeRef::new(cell, end));
    }
    let name = new_sheet(s, p)?;
    s.execute("range.setValues", json!({"range": "A1", "values": rows}))?;
    Ok(as_table(s, name, h, w, source_path))
}

/// Writes the CSV reader's cells in `src` to `sheet` from `at`, as a paste replaces cells: each
/// value as the reader typed it, with the number format it gave (a date stays a date, text it
/// kept as text stays text), and a blank field clearing its cell. Returns the range written.
fn write_parsed(s: &mut Session, sheet: usize, at: CellRef, read: &Workbook, src: RangeRef) -> Result<RangeRef> {
    let end = at.offset(i64::from(src.height()) - 1, i64::from(src.width()) - 1).ok_or_else(doesnt_fit)?;
    let from = read.sheet(0).ok_or(EngineError::NoDocument)?;
    edit(s, |cx| {
        for c in src.iter() {
            let dest = CellRef::new(at.row + (c.row - src.start.row), at.col + (c.col - src.start.col));
            match from.cell(c).filter(|cell| cell.value != Value::Empty) {
                Some(cell) => {
                    let format = &read.styles.get(cell.style).num_fmt;
                    let mut style = cx.wb.sheet(sheet).map(|sh| sh.style_id(dest)).unwrap_or_default();
                    if format.as_str() != "General" {
                        style = cx.wb.styles.derive(style, |st| st.num_fmt = format.clone());
                    }
                    cx.sheet_mut(sheet)?.set_cell(dest, Cell { value: cell.value.clone(), formula: None, style, py: None });
                }
                None => {
                    cx.sheet_mut(sheet)?.remove_cell(dest);
                }
            }
            cx.changed.push((sheet, dest));
        }
        Ok(())
    })?;
    Ok(RangeRef::new(at, end))
}

/// After a paste at a cell: its sheet active and the pasted range selected, as Paste leaves them.
fn pasted(s: &mut Session, sheet: usize, range: RangeRef) -> Result<Json> {
    if s.doc()?.wb.active_sheet() != sheet {
        s.execute("sheet.activate", json!({"sheet": sheet}))?;
    }
    s.execute("selection.set", json!({"range": range.a1()}))?;
    let name = s.doc()?.wb.sheet(sheet).map(|sh| sh.name.clone());
    Ok(json!({"sheet": name, "range": range.a1(), "rows": range.height(), "cols": range.width()}))
}

/// A new sheet for an import, named by `sheet` or the file's name when that name is free.
fn new_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    let name = str_param(p, "sheet").map(str::to_string).or_else(|| {
        str_param(p, "path").and_then(|x| std::path::Path::new(x).file_stem().and_then(std::ffi::OsStr::to_str).map(|f| f.chars().take(31).collect()))
    });
    let r = s.execute("home.insertSheet", json!({"name": name})).or_else(|_| s.execute("home.insertSheet", json!({})))?;
    Ok(r["name"].clone())
}

/// The imported block at A1 of the new sheet as a table with a header row, its columns fitted.
fn as_table(s: &mut Session, name: Json, rows: u32, cols: u32, source_path: Option<&str>) -> Json {
    let range = RangeRef::new(CellRef::new(0, 0), CellRef::new(rows.saturating_sub(1), cols.saturating_sub(1)));
    if let Ok(r) = s.execute("insert.table", json!({"range": range.a1(), "header": true}))
        && let Some(path) = source_path
        && let Some(table) = r["table"].as_str()
        && let Some(sheet) = name.as_str()
    {
        let (table, sheet, path) = (table.to_string(), sheet.to_string(), path.to_string());
        let _ = edit(s, |cx| {
            let si = cx.wb.sheet_index(&sheet).ok_or(EngineError::NoDocument)?;
            if let Some(t) = cx.wb.sheet_mut(si).and_then(|sh| sh.tables.iter_mut().find(|t| t.name == table)) {
                t.source_path = Some(path);
            }
            Ok(())
        });
    }
    let _ = s.execute("home.autofitColumnWidth", json!({"cols": RangeRef::cols(0, cols.saturating_sub(1)).a1()}));
    json!({"sheet": name, "rows": rows, "cols": cols})
}

pub(super) fn from_table_range(s: &mut Session, p: &Json) -> Result<Json> {
    let r = target_range(s, p)?;
    let d = s.doc()?;
    let sh = d.wb.active().ok_or(EngineError::NoDocument)?;
    // A cell in a table means that table: the region around it can reach a title above it.
    let r = match sh.tables.iter().find(|t| t.range.contains(r.start)) {
        Some(t) if r.is_single() => t.range,
        None if r.is_single() => crate::selection::current_region(sh, r.start),
        _ => r,
    };
    let text = crate::display::range_text(&d.wb, d.wb.active_sheet(), r);
    from_csv(s, &json!({"text": text, "delimiter": "\t", "sheet": format!("{} (2)", sh.name).chars().take(31).collect::<String>()}))
}

fn find_table(s: &Session, p: &Json) -> Result<(usize, usize)> {
    let d = s.doc()?;
    if let Some(n) = str_param(p, "table") {
        return d.wb.table(n).ok_or_else(|| bad("table", format!("no table named `{n}`")));
    }
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    let ti = sh
        .tables
        .iter()
        .position(|t| t.range.contains(d.selection.active))
        .ok_or_else(|| EngineError::Disabled("table.refresh".into(), "select a cell in a table".into()))?;
    Ok((sheet, ti))
}

/// Table Design › Refresh, and Existing Connections' Refresh: reads the table's source file again
/// and replaces the table's header and data in one undo step.
pub(super) fn table_refresh(s: &mut Session, p: &Json) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    let (name, source_path) = {
        let d = s.doc()?;
        let t = d.wb.sheet(si).and_then(|sh| sh.tables.get(ti)).ok_or_else(|| bad("table.refresh", "table not found"))?;
        (t.name.clone(), t.source_path.clone())
    };
    let path = source_path.ok_or_else(|| EngineError::Other("This table has no source file to refresh.".into()))?;
    let bytes = read_source(&path)?;
    let imported = parse_import(s, &json!({}), &bytes, false)?;
    let (h, w, header_texts) = match &imported {
        Imported::Records(rows) => {
            let h = u32::try_from(rows.len()).map_err(|_| too_many_cells())?;
            let w = u32::try_from(rows.iter().map(Vec::len).max().unwrap_or(1).max(1)).map_err(|_| too_many_cells())?;
            let header: Vec<String> = rows
                .first()
                .map(|r| (0..w as usize).map(|c| r.get(c).map(crate::cmd::edit::json_to_input).unwrap_or_default()).collect())
                .unwrap_or_default();
            (h, w, header)
        }
        Imported::Csv { wb, src } => {
            let from = wb.sheet(0).ok_or(EngineError::NoDocument)?;
            let header: Vec<String> = (0..src.width())
                .map(|dc| {
                    let c = CellRef::new(src.start.row, src.start.col + dc);
                    let v = from.value(c);
                    v.as_text().map(str::to_string).unwrap_or_else(|| v.display())
                })
                .collect();
            (src.height(), src.width(), header)
        }
    };
    let texts: Vec<Option<String>> = header_texts.into_iter().map(|t| (!t.trim().is_empty()).then_some(t)).collect();
    let names = resized_column_names(&texts);
    let sheet_name = s.doc()?.wb.sheet(si).map(|sh| sh.name.clone()).unwrap_or_default();
    let data_rows = h.saturating_sub(1);
    // Work out the new layout and check that there is room before changing anything: a refused
    // refresh leaves the workbook exactly as it was.
    let (old, new_cols, extras, extra_cells, extra_header_cells, new_range, data_rows) = {
        let d = s.doc()?;
        let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
        let old = sh.tables.get(ti).cloned().ok_or_else(|| bad("table.refresh", "table not found"))?;
        let old_cols = old.columns.clone();
        // File columns match old columns by name, never by position: a new file column must not
        // take the settings of an old column that happens to sit at the same address.
        let mut used = vec![false; old_cols.len()];
        let mut matched = Vec::with_capacity(names.len());
        for name in &names {
            let found = old_cols.iter().enumerate().position(|(i, c)| !used[i] && c.name.eq_ignore_ascii_case(name));
            if let Some(i) = found {
                used[i] = true;
            }
            matched.push(found);
        }
        let extras: Vec<usize> = (0..old_cols.len()).filter(|i| !used[*i]).collect();
        let mut new_cols: Vec<TableColumn> = names
            .iter()
            .enumerate()
            .map(|(i, name)| match matched[i] {
                Some(oi) => TableColumn { name: name.clone(), ..old_cols[oi].clone() },
                None => TableColumn {
                    name: name.clone(),
                    totals: TotalsFn::None,
                    totals_label: None,
                    formula: None,
                    unique_name: None,
                    query_field_id: None,
                    xml: None,
                },
            })
            .collect();
        // Columns the user added are kept to the right of the file's columns, in their order.
        new_cols.extend(extras.iter().map(|&oi| old_cols[oi].clone()));
        let new_w = new_cols.len() as u32;
        let new_h = data_rows.saturating_add(u32::from(old.header_row)).saturating_add(u32::from(old.totals_row));
        if new_w == 0 || new_h == 0 {
            return Err(EngineError::Other("The file has no data rows to put in the table.".into()));
        }
        let end_row = old
            .range
            .start
            .row
            .checked_add(new_h - 1)
            .filter(|r| *r < gridcraft_core::MAX_ROWS)
            .ok_or_else(|| EngineError::Other("The refreshed table would run past the bottom of the sheet.".into()))?;
        let end_col = old
            .range
            .start
            .col
            .checked_add(new_w - 1)
            .filter(|c| *c < gridcraft_core::MAX_COLS)
            .ok_or_else(|| EngineError::Other("The refreshed table would run past the right edge of the sheet.".into()))?;
        let new_range = RangeRef::new(old.range.start, CellRef::new(end_row, end_col));
        let dh = new_h.saturating_sub(old.range.height());
        let dw = new_w.saturating_sub(old.range.width());
        let row_insert = if dh > 0 {
            let start = old
                .range
                .end
                .row
                .checked_add(1)
                .filter(|r| *r < gridcraft_core::MAX_ROWS)
                .ok_or_else(|| EngineError::Other("There isn't room at the bottom of the sheet for the new rows.".into()))?;
            let end = start
                .checked_add(dh - 1)
                .filter(|r| *r < gridcraft_core::MAX_ROWS)
                .ok_or_else(|| EngineError::Other("There isn't room at the bottom of the sheet for the new rows.".into()))?;
            Some(RangeRef::new(CellRef::new(start, old.range.start.col), CellRef::new(end, old.range.end.col)))
        } else {
            None
        };
        let col_insert = if dw > 0 {
            let start = old
                .range
                .end
                .col
                .checked_add(1)
                .filter(|c| *c < gridcraft_core::MAX_COLS)
                .ok_or_else(|| EngineError::Other("There isn't room at the right edge of the sheet for the new columns.".into()))?;
            let end = start
                .checked_add(dw - 1)
                .filter(|c| *c < gridcraft_core::MAX_COLS)
                .ok_or_else(|| EngineError::Other("There isn't room at the right edge of the sheet for the new columns.".into()))?;
            Some(RangeRef::new(CellRef::new(old.range.start.row, start), CellRef::new(new_range.end.row, end)))
        } else {
            None
        };
        if (row_insert.is_some() || col_insert.is_some()) && sh.is_protected() {
            return Err(EngineError::Other("This sheet is protected, so there isn't room to make for the new rows or columns.".into()));
        }
        if let Some(r) = row_insert {
            let moved = RangeRef::new(r.start, CellRef::new(gridcraft_core::MAX_ROWS - 1, r.end.col));
            if sh.tables.iter().enumerate().any(|(i, t)| i != ti && t.range.intersects(&moved)) {
                return Err(EngineError::Other("Another table is in the way, so the refreshed table can't grow to fit the new data.".into()));
            }
        }
        if let Some(r) = col_insert {
            let moved = RangeRef::new(r.start, CellRef::new(r.end.row, gridcraft_core::MAX_COLS - 1));
            if sh.tables.iter().enumerate().any(|(i, t)| i != ti && t.range.intersects(&moved)) {
                return Err(EngineError::Other("Another table is in the way, so the refreshed table can't grow to fit the new data.".into()));
            }
        }
        let touches_merge = |r: &RangeRef| sh.merges.iter().any(|m| m.intersects(r));
        let merge_in_way = touches_merge(&new_range)
            || row_insert.is_some_and(|r| touches_merge(&RangeRef::new(r.start, CellRef::new(gridcraft_core::MAX_ROWS - 1, r.end.col))))
            || col_insert.is_some_and(|r| touches_merge(&RangeRef::new(r.start, CellRef::new(r.end.row, gridcraft_core::MAX_COLS - 1))));
        if merge_in_way {
            return Err(EngineError::Other("Merged cells are in the way, so the refreshed table can't grow to fit the new data.".into()));
        }
        if let Some(r) = row_insert {
            let doomed = RangeRef::new(
                CellRef::new(r.start.row.max(gridcraft_core::MAX_ROWS.saturating_sub(r.height())), r.start.col),
                CellRef::new(gridcraft_core::MAX_ROWS - 1, r.end.col),
            );
            if sh.cells.iter_range(doomed).any(|(_, x)| x.has_content()) {
                return Err(EngineError::Other("There isn't room at the bottom of the sheet for the new rows.".into()));
            }
        }
        if let Some(r) = col_insert {
            let doomed = RangeRef::new(
                CellRef::new(r.start.row, r.start.col.max(gridcraft_core::MAX_COLS.saturating_sub(r.width()))),
                CellRef::new(r.end.row, gridcraft_core::MAX_COLS - 1),
            );
            if sh.cells.iter_range(doomed).any(|(_, x)| x.has_content()) {
                return Err(EngineError::Other("There isn't room at the right edge of the sheet for the new columns.".into()));
            }
        }
        let old_data_rows = old.range.height().saturating_sub(u32::from(old.header_row)).saturating_sub(u32::from(old.totals_row));
        let old_first_data_row = old.range.start.row + u32::from(old.header_row);
        let extra_header_cells: Vec<Option<Cell>> = extras
            .iter()
            .map(|&oi| old.header_row.then(|| sh.cell(CellRef::new(old.range.start.row, old.range.start.col + oi as u32)).cloned()).flatten())
            .collect();
        let extra_cells: Vec<Vec<Option<Cell>>> = extras
            .iter()
            .map(|&oi| {
                let old_col = old.range.start.col + oi as u32;
                (0..old_data_rows).map(|ri| sh.cell(CellRef::new(old_first_data_row + ri, old_col)).cloned()).collect()
            })
            .collect();
        (old, new_cols, extras, extra_cells, extra_header_cells, new_range, data_rows)
    };
    let old_data_rows = old.range.height().saturating_sub(u32::from(old.header_row)).saturating_sub(u32::from(old.totals_row));
    let first_data_row = old.range.start.row + u32::from(old.header_row);
    let dh = new_range.height().saturating_sub(old.range.height());
    let dw = new_range.width().saturating_sub(old.range.width());
    let out = s.grouped("Refresh", |s| {
        // Make room as Excel does, with the program's own Insert Cells command so formulas, merges
        // and comments move with the cells. Only the table's columns (or rows) are shifted.
        if dh > 0 {
            let start = old.range.end.row + 1;
            let end = start + dh - 1;
            let r = RangeRef::new(CellRef::new(start, old.range.start.col), CellRef::new(end, old.range.end.col));
            s.execute("home.insertCells", json!({"sheet": &sheet_name, "range": r.a1(), "shift": "down"}))?;
        }
        if dw > 0 {
            let start = old.range.end.col + 1;
            let end = start + dw - 1;
            let r = RangeRef::new(CellRef::new(old.range.start.row, start), CellRef::new(new_range.end.row, end));
            s.execute("home.insertCells", json!({"sheet": &sheet_name, "range": r.a1(), "shift": "right"}))?;
        }
        edit(s, |cx| {
            let mut changed: Vec<(usize, CellRef)> = Vec::new();
            let file_target_row = |fr: u32| -> Option<u32> {
                if old.header_row {
                    old.range.start.row.checked_add(fr)
                } else if fr > 0 {
                    old.range.start.row.checked_add(fr - 1)
                } else {
                    None
                }
            };
            let mut file_cells: Vec<(CellRef, Option<Cell>)> = Vec::new();
            match &imported {
                Imported::Csv { wb: read, src } => {
                    let from = read.sheet(0).ok_or(EngineError::NoDocument)?;
                    for fr in 0..h {
                        let Some(dest_row) = file_target_row(fr) else { continue };
                        for fc in 0..w {
                            let dest = CellRef::new(dest_row, old.range.start.col + fc);
                            let c = CellRef::new(src.start.row + fr, src.start.col + fc);
                            match from.cell(c).filter(|cell| cell.value != Value::Empty) {
                                Some(cell) => {
                                    let format = read.styles.get(cell.style).num_fmt.clone();
                                    let mut style = cx.wb.sheet(si).map(|sh| sh.style_id(dest)).unwrap_or_default();
                                    if format.as_str() != "General" {
                                        style = cx.wb.styles.derive(style, |st| st.num_fmt = format.clone());
                                    }
                                    file_cells.push((dest, Some(Cell { value: cell.value.clone(), formula: None, style, py: None })));
                                }
                                None => file_cells.push((dest, None)),
                            }
                        }
                    }
                }
                Imported::Records(rows) => {
                    for fr in 0..h {
                        let Some(dest_row) = file_target_row(fr) else { continue };
                        for fc in 0..w {
                            let dest = CellRef::new(dest_row, old.range.start.col + fc);
                            let style = cx.wb.sheet(si).map(|sh| sh.style_id(dest)).unwrap_or_default();
                            let null = Json::Null;
                            let v = rows.get(fr as usize).and_then(|r| r.get(fc as usize)).unwrap_or(&null);
                            let cell = match v {
                                Json::Null => None,
                                Json::Number(n) => Some(Cell { value: Value::number(n.as_f64().unwrap_or(0.0)), formula: None, style, py: None }),
                                Json::Bool(b) => Some(Cell { value: Value::Bool(*b), formula: None, style, py: None }),
                                _ => crate::cmd::edit::input_to_cell(&crate::cmd::edit::json_to_input(v), si, dest, &mut cx.wb)?,
                            };
                            file_cells.push((dest, cell));
                        }
                    }
                }
            }
            for (dest, cell) in file_cells {
                let sh = cx.sheet_mut(si)?;
                match cell {
                    Some(cell) => sh.set_cell(dest, cell),
                    None => {
                        sh.remove_cell(dest);
                    }
                }
                changed.push((si, dest));
            }
            // Headers are the table's column names (deduplicated by Resize Table's rules), not raw
            // file text. A table without a header row writes no header at all.
            if old.header_row {
                for (ci, col) in new_cols.iter().enumerate() {
                    let dest = CellRef::new(old.range.start.row, old.range.start.col + ci as u32);
                    let sh = cx.sheet_mut(si)?;
                    let dest_style = sh.style_id(dest);
                    let style = ci
                        .checked_sub(names.len())
                        .and_then(|i| extra_header_cells.get(i))
                        .and_then(|c| c.as_ref())
                        .map(|c| c.style)
                        .unwrap_or(dest_style);
                    sh.set_cell(dest, Cell { value: Value::text(col.name.as_str()), style, ..Default::default() });
                    changed.push((si, dest));
                }
            }
            // Put kept user columns on the right, keeping their old rows' cells.
            for (ei, cells) in extra_cells.iter().enumerate() {
                let old_col = old.range.start.col + extras[ei] as u32;
                let dest_col = old.range.start.col + (names.len() + ei) as u32;
                for ri in 0..data_rows {
                    let dest = CellRef::new(first_data_row + ri, dest_col);
                    let sh = cx.sheet_mut(si)?;
                    if ri < old_data_rows {
                        match cells.get(ri as usize) {
                            Some(Some(cell)) => {
                                let mut cell = cell.clone();
                                if dest_col != old_col
                                    && let Some(f) = cell.formula.as_ref()
                                    && let Some(e) = f.expr()
                                {
                                    let moved = gridcraft_formula::adjust::shift_relative(e, 0, i64::from(dest_col) - i64::from(old_col));
                                    cell.formula =
                                        Some(std::sync::Arc::new(Formula { array: f.array, dynamic: f.dynamic, ..Formula::from_expr(moved) }));
                                }
                                sh.set_cell(dest, cell);
                            }
                            _ => {
                                sh.remove_cell(dest);
                            }
                        }
                    } else {
                        sh.remove_cell(dest);
                    }
                    changed.push((si, dest));
                }
            }
            // A calculated column's formula fills the new rows. The stored formula is relative to
            // the column's first data row; structured references stay the same on every row.
            for (ci, col) in new_cols.iter().enumerate() {
                let formula_text: Option<String> = if let Some(f) = col.formula.clone() {
                    Some(f)
                } else if let Some(ei) = ci.checked_sub(names.len()) {
                    extra_cells.get(ei).and_then(|cells| {
                        if old_data_rows == 0 {
                            return None;
                        }
                        let first = cells.first()?.as_ref()?.formula.as_ref()?;
                        let first_expr = first.expr()?;
                        for ri in 0..old_data_rows {
                            let cell = cells.get(ri as usize)?.as_ref()?;
                            let e = cell.formula.as_ref()?.expr()?;
                            let moved = gridcraft_formula::adjust::shift_relative(first_expr.clone(), i64::from(ri), 0);
                            if moved != e {
                                return None;
                            }
                        }
                        Some(format!("={}", first.text))
                    })
                } else {
                    None
                };
                let Some(text) = formula_text else { continue };
                let dest_col = old.range.start.col + ci as u32;
                for ri in old_data_rows..data_rows {
                    let dest_row = first_data_row + ri;
                    let dest = CellRef::new(dest_row, dest_col);
                    let style = cx
                        .wb
                        .sheet(si)
                        .map(|sh| {
                            let above = CellRef::new(dest_row.saturating_sub(1), dest_col);
                            sh.cell(above).map(|c| c.style).unwrap_or_else(|| sh.style_id(dest))
                        })
                        .unwrap_or_default();
                    if let Some(cell) = calculated_cell(&text, first_data_row, dest_row, style) {
                        cx.sheet_mut(si)?.set_cell(dest, cell);
                        changed.push((si, dest));
                    }
                }
            }
            // Old table cells now outside the smaller table are cleared.
            let stale: Vec<CellRef> = old.range.iter().filter(|c| !new_range.contains(*c)).collect();
            for c in stale {
                cx.sheet_mut(si)?.remove_cell(c);
                changed.push((si, c));
            }
            let sh = cx.sheet_mut(si)?;
            if let Some(t) = sh.tables.get_mut(ti) {
                t.range = new_range;
                t.columns = new_cols;
            }
            // Keep the totals row below the new data, with its functions and labels.
            crate::cmd::insert::write_totals(sh, ti);
            cx.changed.extend(changed);
            cx.structural = true;
            Ok(())
        })?;
        Ok(json!({"table": name.clone(), "sheet": sheet_name.clone(), "range": new_range.a1(), "rows": h, "cols": w}))
    })?;
    Ok(out)
}

/// A calculated-column formula in the cell of `target_row`, adjusted from the column's first
/// data row.
fn calculated_cell(formula: &str, first_data_row: u32, target_row: u32, style: gridcraft_model::StyleId) -> Option<Cell> {
    let base = Formula::new(formula);
    let expr = base.expr()?;
    let moved =
        if target_row > first_data_row { gridcraft_formula::adjust::shift_relative(expr, i64::from(target_row - first_data_row), 0) } else { expr };
    Some(Cell { value: Value::Empty, formula: Some(std::sync::Arc::new(Formula::from_expr(moved))), style, py: None })
}

pub(super) fn queries(s: &mut Session, _: &Json) -> Result<Json> {
    let d = s.doc()?;
    Ok(Json::Array(
        d.wb.sheets
            .iter()
            .flat_map(|sh| {
                sh.tables.iter().map(move |t| {
                    json!({
                        "name": t.name,
                        "sheet": sh.name,
                        "range": t.range.a1(),
                        "rows": t.range.height().saturating_sub(1),
                        "sourcePath": t.source_path,
                    })
                })
            })
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn s() -> Session {
        let mut s = Session::new();
        s.new_workbook();
        s
    }

    #[test]
    fn from_table_range_takes_the_table_not_the_title_above_it() {
        use gridcraft_core::{CellRef, Value};
        let mut s = s();
        for (cell, input) in [("A1", "Title"), ("A2", "Region"), ("B2", "Q1"), ("A3", "North"), ("B3", "5")] {
            s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
        }
        s.execute("insert.table", json!({"range": "A2:B3", "header": true})).unwrap();
        s.execute("selection.set", json!({"range": "B3"})).unwrap();
        s.execute("data.fromTableRange", json!({})).unwrap();
        let sh = s.doc().unwrap().wb.active().unwrap();
        assert_eq!(sh.value(CellRef::parse("A1").unwrap()), Value::text("Region"), "the header row comes first");
        assert_eq!(sh.value(CellRef::parse("B2").unwrap()), Value::Number(5.0));
    }

    #[test]
    fn pasted_text_keeps_its_place_formats_and_sheet() {
        use gridcraft_core::{CellRef, Value};
        let mut s = s();
        s.execute("cell.set", json!({"cell": "B2", "input": "old"})).unwrap();
        // Another sheet is active when the paste aimed at Sheet1 runs.
        s.execute("home.insertSheet", json!({"name": "Other"})).unwrap();
        // A separator rules out JSON (`[Draft]` is a field), and the blank first field keeps the
        // rest one column right of `at`.
        let text = "\t[Draft]\t2026-01-15\n\t\t15%";
        s.execute("data.fromTextCsv", json!({"text": text, "delimiter": "\t", "at": "Sheet1!B2"})).unwrap();
        let d = s.doc().unwrap();
        let sh = d.wb.active().unwrap();
        assert_eq!(sh.name, "Sheet1", "the paste shows its sheet");
        let at = |a1: &str| CellRef::parse(a1).unwrap();
        assert_eq!(sh.value(at("B2")), Value::Empty, "a blank field clears what was there");
        assert_eq!(sh.value(at("C2")), Value::text("[Draft]"));
        for a1 in ["D2", "D3"] {
            assert!(matches!(sh.value(at(a1)), Value::Number(_)), "{a1}");
            assert_ne!(d.wb.styles.get(sh.style_id(at(a1))).num_fmt.as_str(), "General", "{a1} keeps the format the reader gave it");
        }
        let other = d.wb.sheet(d.wb.sheet_index("Other").unwrap()).unwrap();
        assert!(other.used_range().is_none(), "the active sheet at OK is left alone");
    }

    #[test]
    fn a_paste_clears_under_trailing_blanks_and_dates_follow_the_workbooks_date_system() {
        use gridcraft_core::{CellRef, DateSystem, Value};
        let at = |a1: &str| CellRef::parse(a1).unwrap();
        let pasted = |system: DateSystem| {
            let mut s = s();
            std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).date_system = system;
            s.execute("range.setValues", json!({"range": "B1", "values": [["x", "y"], ["z", "w"]]})).unwrap();
            // The second field and the second record are blank: they clear C1 and B2:C2.
            s.execute("data.fromTextCsv", json!({"text": "2026-01-15,\n,\n", "delimiter": ",", "at": "B1"})).unwrap();
            let sh = s.doc().unwrap().wb.active().unwrap().clone();
            for a1 in ["C1", "B2", "C2"] {
                assert_eq!(sh.value(at(a1)), Value::Empty, "{a1}");
            }
            match sh.value(at("B1")) {
                Value::Number(n) => n,
                v => panic!("{v:?}"),
            }
        };
        // The same day is 1,462 serials lower in the 1904 date system.
        assert_eq!(pasted(DateSystem::D1900) - pasted(DateSystem::D1904), 1462.0);

        // Text of blank fields only clears the cells it covers.
        let mut s = s();
        s.execute("range.setValues", json!({"range": "B1", "values": [["x", "y", "z"]]})).unwrap();
        s.execute("data.fromTextCsv", json!({"text": ",", "delimiter": ",", "at": "B1"})).unwrap();
        let sh = s.doc().unwrap().wb.active().unwrap();
        assert_eq!((sh.value(at("B1")), sh.value(at("C1"))), (Value::Empty, Value::Empty));
        assert_eq!(sh.value(at("D1")), Value::text("z"), "past the text's two fields");
    }

    #[test]
    fn a_paste_with_more_records_or_fields_than_a_sheet_has_is_refused() {
        use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS, Value};
        let mut s = s();
        s.execute("cell.set", json!({"cell": "A1", "input": "old"})).unwrap();
        // One record per line break, so a record past the last row; then a field past the last column.
        let long = format!("new{}", "\n".repeat(MAX_ROWS as usize + 1));
        let wide = format!("new{}", ",".repeat(MAX_COLS as usize));
        for text in [long, wide] {
            let err = s.execute("data.fromTextCsv", json!({"text": text, "delimiter": ",", "at": "A1"})).expect_err("too large");
            assert!(err.to_string().contains("more rows or columns"), "{err}");
            let sh = s.doc().unwrap().wb.active().unwrap();
            assert_eq!(sh.value(CellRef::parse("A1").unwrap()), Value::text("old"), "nothing is written");
        }
        // A record exactly as wide as the sheet fits.
        let fits = format!("new{}x", ",".repeat(MAX_COLS as usize - 1));
        s.execute("data.fromTextCsv", json!({"text": fits, "delimiter": ",", "at": "A1"})).unwrap();
        let sh = s.doc().unwrap().wb.active().unwrap();
        assert_eq!(sh.value(CellRef::new(0, MAX_COLS - 1)), Value::text("x"));
    }

    #[test]
    fn a_separator_is_one_character_the_reader_can_split_at() {
        let mut s = s();
        for bad in ["||", "", "\"", "€"] {
            assert!(s.execute("data.fromTextCsv", json!({"text": "a||b", "delimiter": bad})).is_err(), "{bad:?}");
        }
        // Up to U+00FF the reader splits at the character itself.
        let out = s.execute("data.fromTextCsv", json!({"text": "a§b\n1§2", "delimiter": "§"})).unwrap();
        assert_eq!(out["cols"].as_u64(), Some(2), "{out}");
    }

    #[test]
    fn sparse_imports_are_refused_before_their_rows_are_built() {
        let mut s = s();
        let sheets = s.doc().unwrap().wb.sheets.len();
        // 5,000 records with one field each: 5,001 × 5,000 slots once every record gets every field.
        let records: Vec<_> = (0..5_000).map(|i| json!({ format!("k{i}"): i })).collect();
        let text = serde_json::to_string(&records).unwrap();
        let err = s.execute("data.getData", json!({"text": text})).expect_err("too many cells");
        assert!(err.to_string().contains("too large"), "{err}");
        // A CSV whose last line reaches 16,001 columns, 1,000 lines down.
        let text = format!("1{}{}x", "\n".repeat(999), ",".repeat(16_000));
        let err = s.execute("data.fromTextCsv", json!({"text": text})).expect_err("too many cells");
        assert!(err.to_string().contains("too large"), "{err}");
        assert_eq!(s.doc().unwrap().wb.sheets.len(), sheets);
        // Small imports still work.
        let out = s.execute("data.getData", json!({"text": r#"[{"a": 1}, {"b": 2}]"#})).unwrap();
        assert_eq!((out["rows"].as_u64(), out["cols"].as_u64()), (Some(3), Some(2)), "{out}");
    }
}
