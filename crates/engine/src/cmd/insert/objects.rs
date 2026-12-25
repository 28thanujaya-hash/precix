use super::{
    Anchor, CellPicture, CellRef, Color, EngineError, Image, ImageFormat, Json, MAX_OBJECT_OFFSET, ObjKind, ObjRef, PROTECTED, Result, Session,
    Shape, ShapeKind, Sparkline, SparklineKind, anchor_mode_name, anchor_mode_param, bad, bool_param, cell_param, edit, f64_param, json,
    locked_cell_error, ok, size_cap, str_param, u32_param,
};

#[cfg(test)]
pub(super) fn compiled() -> bool {
    true
}

pub(super) fn insert_sparkline(s: &mut Session, p: &Json) -> Result<Json> {
    if bool_param(p, "update").unwrap_or(false) {
        let (sheet, cell) = {
            let d = s.doc()?;
            (d.wb.active_sheet(), d.selection.active)
        };
        let kind = str_param(p, "type").map(|t| match t {
            "column" => SparklineKind::Column,
            "winLoss" => SparklineKind::WinLoss,
            _ => SparklineKind::Line,
        });
        let markers = bool_param(p, "markers");
        let color = str_param(p, "color").and_then(Color::from_hex);
        let marker_color = str_param(p, "markerColor").and_then(Color::from_hex);
        let point_color = str_param(p, "pointColor").and_then(Color::from_hex);
        let [first, last, high, low, negative] = ["first", "last", "high", "low", "negative"].map(|key| bool_param(p, key));
        return edit(s, |cx| {
            let lines = &mut cx.sheet_mut(sheet)?.sparklines;
            let group =
                lines.iter().find(|x| x.cell == cell).ok_or_else(|| bad("insert.sparkline", "no sparkline in the active cell"))?.group.map(|g| g.id);
            // The sparklines of a group share their settings, on screen and in the file.
            for line in lines.iter_mut().filter(|x| x.cell == cell || (group.is_some() && x.group.map(|g| g.id) == group)) {
                if let Some(k) = kind {
                    line.kind = k;
                }
                if let Some(m) = markers {
                    line.markers = m;
                }
                if let Some(c) = color {
                    line.color = c;
                }
                if let Some(c) = marker_color {
                    line.points.markers = Some(c);
                    line.markers = true;
                }
                let points = &mut line.points;
                for (mark, on) in [
                    (&mut points.first, first),
                    (&mut points.last, last),
                    (&mut points.high, high),
                    (&mut points.low, low),
                    (&mut points.negative, negative),
                ] {
                    if let Some(on) = on {
                        mark.on = on;
                        if point_color.is_some() {
                            mark.color = point_color;
                        }
                    }
                }
            }
            Ok(json!({"cell": cell.a1()}))
        });
    }
    let src = str_param(p, "range").ok_or_else(|| bad("insert.sparkline", "missing `range`"))?.to_string();
    let loc = cell_param(s, p, "location")?.ok_or_else(|| bad("insert.sparkline", "missing `location`"))?;
    let kind = match str_param(p, "type") {
        Some("column") => SparklineKind::Column,
        Some("winLoss") => SparklineKind::WinLoss,
        _ => SparklineKind::Line,
    };
    let markers = bool_param(p, "markers").unwrap_or(false);
    let sheet = s.doc()?.wb.active_sheet();
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        sh.sparklines.retain(|x| x.cell != loc);
        sh.sparklines.push(Sparkline {
            cell: loc,
            source: src.clone(),
            kind,
            color: Color::Theme(4, 0),
            markers,
            group: None,
            points: Default::default(),
        });
        Ok(Json::Null)
    })
}

pub(super) fn insert_picture(s: &mut Session, p: &Json) -> Result<Json> {
    let placement = str_param(p, "placement").unwrap_or("overCells");
    if !matches!(placement, "cell" | "overCells") {
        return Err(bad("insert.picture", "placement must be cell or overCells"));
    }
    let data = if let Some(b) = str_param(p, "base64") {
        crate::io::base64_decode(b).ok_or_else(|| bad("insert.picture", "invalid base64"))?
    } else if let Some(path) = str_param(p, "path") {
        crate::io::read_file(path)?
    } else {
        s.ui_requests.push(crate::UiRequest::Dialog("insertPicture".into(), json!({"placement": placement})));
        return ok();
    };
    // Change Picture: the new picture takes the place, the width and the description of the old one.
    if let Some(id) = u32_param(p, "replace") {
        let (sheet, o) = object_param(s, &json!({"kind": "image", "id": id}), "insert.picture")?;
        if s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.is_protected()) {
            return Err(EngineError::Other(PROTECTED.into()));
        }
        let mime = validate_cell_picture(&data)?;
        let (w, h) = crate::io::image_size(&data).unwrap_or((320, 240));
        return edit(s, |cx| {
            let image = find_image(cx.sheet_mut(sheet)?, o.id)?;
            image.anchor.height = image.anchor.width * h.max(1) as f32 / w.max(1) as f32;
            image.data = data.into();
            image.mime = mime.into();
            Ok(json!({"image": id}))
        });
    }
    if placement == "cell" {
        let mime = validate_cell_picture(&data)?;
        let d = s.doc()?;
        let sheet = d.wb.active_sheet();
        let sh = d.wb.active().ok_or(EngineError::NoDocument)?;
        let at = match str_param(p, "at") {
            Some(a) => CellRef::parse(a).ok_or_else(|| bad("insert.picture", "invalid cell address"))?,
            None => d.selection.active,
        };
        let at = sh.merge_at(at).map(|r| r.start).unwrap_or(at);
        let style = sh.style_id(at);
        if sh.is_protected() && d.wb.styles.get(style).protection.locked && locked_cell_error(sh, at, &d.unlocked_ranges).is_some() {
            return Err(EngineError::Other("This cell is on a protected sheet, so it can't be changed.".into()));
        }
        let picture = CellPicture { data, mime: mime.into(), alt: str_param(p, "alt").unwrap_or("").into() };
        return edit(s, |cx| {
            cx.sheet_mut(sheet)?.set_picture(at, std::sync::Arc::new(picture));
            cx.touch(sheet, at);
            Ok(json!({"cell": at.a1(), "placement": "cell"}))
        });
    }
    if data.len() > 64 * 1024 * 1024 {
        return Err(bad("insert.picture", "image larger than 64 MB"));
    }
    let mime = str_param(p, "mime")
        .map(str::to_string)
        .unwrap_or_else(|| if data.starts_with(&[0x89, b'P', b'N', b'G']) { "image/png".into() } else { "image/jpeg".into() });
    let (w, h) = crate::io::image_size(&data).unwrap_or((320, 240));
    let d = s.doc()?;
    // Sheet protection locks drawing objects, as for a text box's text.
    if d.wb.active().is_some_and(|sh| sh.is_protected()) {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    let id = d.wb.next_object_id();
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    let scale = (640.0 / w.max(1) as f32).min(1.0);
    let img = Image {
        id,
        anchor: Anchor {
            cell: at,
            dx: 0.0,
            dy: 0.0,
            width: f64_param(p, "width").map(|v| v as f32).unwrap_or(w as f32 * scale),
            height: f64_param(p, "height").map(|v| v as f32).unwrap_or(h as f32 * scale),
            // Excel inserts pictures as "Move but don't size with cells" (`editAs="oneCell"`).
            mode: anchor_mode_param(p).unwrap_or(gridcraft_model::AnchorMode::MoveOnly),
        },
        data: data.into(),
        mime,
        alt: str_param(p, "alt").unwrap_or("").into(),
        format: Default::default(),
    };
    let sheet = d.wb.active_sheet();
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.images.push(img);
        Ok(json!({"image": id}))
    })
}

/// Validate before mutating the workbook; header dimensions alone do not prove the pixels decode.
pub(crate) fn validate_cell_picture(data: &[u8]) -> Result<&'static str> {
    validate_picture(data, "insert.picture")
}

/// Validates a PNG/JPEG picture as pictures are accepted from commands of `cmd`.
pub(crate) fn validate_picture(data: &[u8], cmd: &str) -> Result<&'static str> {
    if data.len() > 16 * 1024 * 1024 {
        return Err(bad(cmd, "cell pictures must be at most 16 MiB"));
    }
    let format = image::guess_format(data).map_err(|_| bad(cmd, "choose a valid PNG or JPEG picture"))?;
    let mime = match format {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        _ => return Err(bad(cmd, "cell pictures support PNG and JPEG")),
    };
    let (width, height) =
        image::ImageReader::with_format(std::io::Cursor::new(data), format).into_dimensions().map_err(|_| bad(cmd, "invalid image dimensions"))?;
    if width == 0 || height == 0 || width > 8192 || height > 8192 || u64::from(width) * u64::from(height) > 16_000_000 {
        return Err(bad(cmd, "cell pictures are limited to 8192 pixels per side and 16 million pixels"));
    }
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(|_| bad(cmd, "picture cannot be decoded within the 64 MiB limit"))?;
    Ok(mime)
}

fn shape_kind(name: &str) -> Option<ShapeKind> {
    Some(match name {
        "rectangle" => ShapeKind::Rectangle,
        "roundedRectangle" => ShapeKind::RoundedRectangle,
        "ellipse" | "oval" => ShapeKind::Ellipse,
        "triangle" => ShapeKind::Triangle,
        "line" => ShapeKind::Line,
        "arrow" => ShapeKind::Arrow,
        "textBox" => ShapeKind::TextBox,
        _ => return None,
    })
}

/// Shape Format › Edit Shape: the shape becomes another one and keeps the rest.
pub(super) fn shape_set_kind(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "shape.setKind";
    let id = u32_param(p, "id").ok_or_else(|| bad(CMD, "missing `id`"))?;
    let kind = str_param(p, "kind").and_then(shape_kind).ok_or_else(|| bad(CMD, "unknown shape `kind`"))?;
    let sheet = s.doc()?.wb.active_sheet();
    edit(s, |cx| {
        let shape = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|x| x.id == id).ok_or_else(|| bad(CMD, "no such shape"))?;
        // Ink, icons, equations and decorative text draw their own content, not an outline.
        if !matches!(
            shape.kind,
            ShapeKind::Rectangle
                | ShapeKind::RoundedRectangle
                | ShapeKind::Ellipse
                | ShapeKind::Triangle
                | ShapeKind::Line
                | ShapeKind::Arrow
                | ShapeKind::TextBox
        ) {
            return Err(bad(CMD, "only drawn shapes change to another shape"));
        }
        shape.kind = kind;
        Ok(json!({"shape": id}))
    })
}

/// Shape Format › Shape Effects / Format Shape: a shape's fill, outline, line width and shadow.
pub(super) fn shape_format(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "shape.format";
    let id = u32_param(p, "id").ok_or_else(|| bad(CMD, "missing `id`"))?;
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let current = d.wb.active().and_then(|sh| sh.shapes.iter().find(|x| x.id == id)).cloned().ok_or_else(|| bad(CMD, "no such shape"))?;
    let mut updated = current.clone();
    if let Some(v) = p.get("shadow") {
        updated.format.shadow = match v {
            Json::Bool(false) => None,
            Json::String(s) => Some(Color::from_hex(s).ok_or_else(|| bad(CMD, "`shadow` must be a hex colour or false"))?),
            _ => return Err(bad(CMD, "`shadow` must be a hex colour or false")),
        };
    }
    if let Some(v) = p.get("fill") {
        match v {
            Json::String(s) if s.eq_ignore_ascii_case("none") => {
                updated.fill = Color::Auto;
                updated.format.no_fill = true;
            }
            Json::String(s) => {
                updated.fill = Color::from_hex(s).ok_or_else(|| bad(CMD, "`fill` must be a hex colour or \"none\""))?;
                updated.format.no_fill = false;
            }
            _ => return Err(bad(CMD, "`fill` must be a hex colour or \"none\"")),
        }
    }
    if let Some(v) = p.get("line") {
        match v {
            Json::String(s) if s.eq_ignore_ascii_case("none") => updated.format.no_line = true,
            Json::String(s) => {
                updated.line = Color::from_hex(s).ok_or_else(|| bad(CMD, "`line` must be a hex colour or \"none\""))?;
                updated.format.no_line = false;
            }
            _ => return Err(bad(CMD, "`line` must be a hex colour or \"none\"")),
        }
    }
    if let Some(v) = p.get("lineWidth") {
        let w = v.as_f64().filter(|n| n.is_finite()).ok_or_else(|| bad(CMD, "`lineWidth` must be a number of points"))?;
        if !(0.0..=1584.0).contains(&w) {
            return Err(bad(CMD, "`lineWidth` must be between 0 and 1584 points"));
        }
        updated.format.line_width_pt = Some(w);
    }
    if updated == current {
        return ok();
    }
    edit(s, |cx| {
        let shape = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|x| x.id == id).ok_or_else(|| bad(CMD, "no such shape"))?;
        *shape = updated;
        Ok(json!({"shape": id}))
    })
}

pub(super) fn insert_shape(s: &mut Session, p: &Json) -> Result<Json> {
    let kind = str_param(p, "kind").and_then(shape_kind).unwrap_or(ShapeKind::Rectangle);
    let d = s.doc()?;
    let id = d.wb.next_object_id();
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    let fill = crate::cmd::format::color_param(p.get("fill")).unwrap_or(if kind == ShapeKind::TextBox {
        Color::rgb(255, 255, 255)
    } else {
        Color::Theme(4, 0)
    });
    let line = crate::cmd::format::color_param(p.get("line")).unwrap_or(if kind == ShapeKind::TextBox {
        Color::rgb(0x80, 0x80, 0x80)
    } else {
        Color::Theme(4, -250)
    });
    let shape = Shape {
        id,
        kind,
        anchor: Anchor {
            cell: at,
            dx: 0.0,
            dy: 0.0,
            width: f64_param(p, "width").unwrap_or(144.0) as f32,
            height: f64_param(p, "height").unwrap_or(if kind == ShapeKind::Line { 0.0 } else { 96.0 }) as f32,
            mode: anchor_mode_param(p).unwrap_or_default(),
        },
        fill,
        line,
        text: str_param(p, "text").unwrap_or("").into(),
        format: Default::default(),
        rotation: 0.0,
        math: Default::default(),
    };
    let sheet = d.wb.active_sheet();
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.shapes.push(shape);
        Ok(json!({"shape": id}))
    })
}

/// A text box holds at most as many characters as a cell.
const SHAPE_TEXT_MAX_CHARS: usize = 32_767;

pub(super) fn shape_set_text(s: &mut Session, p: &Json) -> Result<Json> {
    let id =
        p.get("id").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()).ok_or_else(|| bad("shape.setText", "`id` must be a text box id"))?;
    let text = str_param(p, "text").ok_or_else(|| bad("shape.setText", "`text` must be a string"))?;
    if text.chars().nth(SHAPE_TEXT_MAX_CHARS).is_some() {
        return Err(bad("shape.setText", "`text` is longer than 32,767 characters"));
    }
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.active().ok_or_else(|| bad("shape.setText", "no such text box"))?;
    let shape = sh.shapes.iter().find(|shape| shape.id == id).ok_or_else(|| bad("shape.setText", "no such text box"))?;
    if !matches!(shape.kind, ShapeKind::TextBox | ShapeKind::WordArt) {
        return Err(bad("shape.setText", "the shape is not a text box"));
    }
    if shape.kind == ShapeKind::WordArt && text.is_empty() {
        return Err(bad("shape.setText", "Text Art text must not be empty"));
    }
    if shape.kind == ShapeKind::WordArt && text.chars().nth(crate::cmd::wordart::MAX_CHARS).is_some() {
        return Err(bad("shape.setText", format!("`text` is longer than {} characters", crate::cmd::wordart::MAX_CHARS)));
    }
    // Sheet protection locks drawing objects (there is no "edit objects" allowance yet).
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    if shape.text == text {
        return ok();
    }
    edit(s, |cx| {
        let shape = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|shape| shape.id == id).ok_or_else(|| bad("shape.setText", "no such text box"))?;
        shape.text = text.into();
        Ok(Json::Null)
    })
}

/// The floating object a `{kind, id}` command names on the active sheet. Unknown kinds and
/// objects are errors, so a stale id never succeeds silently.
fn object_param(s: &Session, p: &Json, cmd: &str) -> Result<(usize, ObjRef)> {
    let id = u32_param(p, "id").ok_or_else(|| bad(cmd, "missing `id`"))?;
    let kind =
        str_param(p, "kind").and_then(ObjKind::parse).ok_or_else(|| bad(cmd, "kind must be chart, image, shape, slicer, equation or control"))?;
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let o = ObjRef::new(kind, id);
    if !d.wb.sheet(sheet).is_some_and(|sh| sh.has_object(o)) {
        return Err(bad(cmd, "no such object"));
    }
    // A locked form control on a protected sheet stays as it is.
    crate::cmd::controls::check_objects_unlocked(s, sheet, kind, &[id])?;
    Ok((sheet, o))
}

fn find_image(sh: &mut gridcraft_model::Sheet, id: u32) -> Result<&mut Image> {
    sh.images.iter_mut().find(|i| i.id == id).ok_or_else(|| bad("picture", "no such picture"))
}

/// The picture `id` names on the active sheet, when the sheet lets its objects change.
fn picture_param(s: &Session, p: &Json, cmd: &str) -> Result<(usize, Image)> {
    let mut p = p.clone();
    p["kind"] = json!("image");
    let (sheet, o) = object_param(s, &p, cmd)?;
    let sh = s.doc()?.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    let image = sh.images.iter().find(|i| i.id == o.id).cloned().ok_or_else(|| bad(cmd, "no such picture"))?;
    Ok((sheet, image))
}

pub(super) fn reset_picture(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, image) = picture_param(s, p, "picture.reset")?;
    let (w, h) = crate::io::image_size(&image.data).unwrap_or((320, 240));
    let scale = (640.0 / w.max(1) as f32).min(1.0);
    let (width, height) = (w as f32 * scale, h as f32 * scale);
    edit(s, |cx| {
        let found = find_image(cx.sheet_mut(sheet)?, image.id)?;
        found.format = ImageFormat::default();
        (found.anchor.width, found.anchor.height) = (width, height);
        Ok(json!({"width": width, "height": height}))
    })
}

fn bool_setting(p: &Json, keys: &[&str], cmd: &str) -> Result<Option<bool>> {
    for key in keys {
        if let Some(v) = p.get(*key) {
            return v.as_bool().map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be true or false")));
        }
    }
    Ok(None)
}

fn number_setting(p: &Json, keys: &[&str], cmd: &str) -> Result<Option<f64>> {
    for key in keys {
        if let Some(v) = p.get(*key) {
            let n = v.as_f64().filter(|n| n.is_finite()).ok_or_else(|| bad(cmd, format!("`{key}` must be a number")))?;
            return Ok(Some(n));
        }
    }
    Ok(None)
}

pub(super) fn picture_format(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "picture.format";
    let (sheet, image) = picture_param(s, p, CMD)?;
    let mut format = image.format.clone();
    if let Some(v) = p.get("borderColor").or_else(|| p.get("border_color")) {
        format.border_color = match v {
            Json::Null => None,
            Json::String(s) if s.eq_ignore_ascii_case("none") || s.eq_ignore_ascii_case("auto") => None,
            Json::String(s) => Some(Color::from_hex(s).ok_or_else(|| bad(CMD, "`borderColor` must be a hex colour or null"))?),
            _ => return Err(bad(CMD, "`borderColor` must be a hex colour or null")),
        };
    }
    if let Some(width) = number_setting(p, &["borderWidth", "borderWidthPt", "border_width"], CMD)? {
        if !(0.0..=1584.0).contains(&width) {
            return Err(bad(CMD, "`borderWidth` must be between 0 and 1584 points"));
        }
        format.border_width_pt = width as f32;
    }
    if let Some(shadow) = bool_setting(p, &["shadow"], CMD)? {
        format.shadow = shadow;
    }
    if let Some(rounded) = bool_setting(p, &["rounded", "roundedCorners", "rounded_corners"], CMD)? {
        format.rounded_corners = rounded;
    }
    if let Some(brightness) = number_setting(p, &["brightness"], CMD)? {
        if !(-100.0..=100.0).contains(&brightness) || brightness.fract() != 0.0 {
            return Err(bad(CMD, "`brightness` must be a whole number from -100 to 100"));
        }
        format.brightness = brightness as i16;
    }
    if let Some(contrast) = number_setting(p, &["contrast"], CMD)? {
        if !(-100.0..=100.0).contains(&contrast) || contrast.fract() != 0.0 {
            return Err(bad(CMD, "`contrast` must be a whole number from -100 to 100"));
        }
        format.contrast = contrast as i16;
    }
    if let Some(transparency) = number_setting(p, &["transparency"], CMD)? {
        if !(0.0..=100.0).contains(&transparency) || transparency.fract() != 0.0 {
            return Err(bad(CMD, "`transparency` must be a whole number from 0 to 100"));
        }
        format.transparency = transparency as u8;
    }
    if let Some(grayscale) = bool_setting(p, &["grayscale", "grayScale"], CMD)? {
        format.grayscale = grayscale;
    }
    let id = image.id;
    edit(s, |cx| {
        find_image(cx.sheet_mut(sheet)?, id)?.format = format;
        Ok(json!({"image": id}))
    })
}

/// Stored pixels for `image` at `ppi`, or `None` when the new bytes should not replace the old:
/// the picture is already small enough and re-encoding did not shrink it.
fn compressed_picture_bytes(image: &Image, ppi: f64) -> Option<Vec<u8>> {
    let data = image.data.as_slice();
    let (w, h) = crate::io::image_size(data)?;
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 64_000_000 {
        return None;
    }
    let format = image::guess_format(data).ok()?;
    if !matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg) {
        return None;
    }
    // Sheet extents are pixels at 96 dpi; the picture needs no more pixels than its display size
    // at the chosen resolution, and never more than it already has.
    let need_w = (f64::from(image.anchor.width.max(0.0)) * ppi / 96.0).floor().max(1.0);
    let need_h = (f64::from(image.anchor.height.max(0.0)) * ppi / 96.0).floor().max(1.0);
    let max_w = (need_w as u64).clamp(1, u64::from(w)) as u32;
    let max_h = (need_h as u64).clamp(1, u64::from(h)) as u32;
    // The larger ratio keeps a stretched picture sharp in both directions.
    let scale = (f64::from(max_w) / f64::from(w)).max(f64::from(max_h) / f64::from(h)).min(1.0);
    let new_w = ((f64::from(w) * scale).round() as u32).clamp(1, w);
    let new_h = ((f64::from(h) * scale).round() as u32).clamp(1, h);
    // Writing a JPEG again only loses quality when no pixels are taken away.
    if format == image::ImageFormat::Jpeg && (new_w, new_h) == (w, h) {
        return None;
    }
    let decoded = image::load_from_memory(data).ok()?;
    let resized = if decoded.width() != new_w || decoded.height() != new_h {
        decoded.resize_exact(new_w, new_h, image::imageops::FilterType::Triangle)
    } else {
        decoded
    };
    let mut out = Vec::new();
    resized.write_to(&mut std::io::Cursor::new(&mut out), format).ok()?;
    (out.len() < data.len()).then_some(out)
}

/// Shape Format › Compress Pictures: shrinks one picture or every picture on the active sheet
/// to the pixels its displayed size needs at `ppi`, in one undo step.
pub(super) fn compress_pictures(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "picture.compress";
    let ppi =
        f64_param(p, "ppi").filter(|v| v.is_finite() && (1.0..=2400.0).contains(v)).ok_or_else(|| bad(CMD, "`ppi` must be between 1 and 2400"))?;
    let only = match p.get("id") {
        None | Some(Json::Null) => None,
        Some(v) => Some(v.as_u64().and_then(|x| u32::try_from(x).ok()).ok_or_else(|| bad(CMD, "`id` must be a picture id"))?),
    };
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    if let Some(id) = only
        && !sh.images.iter().any(|i| i.id == id)
    {
        return Err(bad(CMD, "no such picture"));
    }
    let targets: Vec<&Image> = sh.images.iter().filter(|i| only.is_none_or(|id| i.id == id)).collect();
    let mut before = 0u64;
    let mut after = 0u64;
    let mut changed = 0u64;
    let mut replacements: Vec<(u32, std::sync::Arc<Vec<u8>>)> = Vec::new();
    for &image in &targets {
        let old_len = image.data.len() as u64;
        before += old_len;
        if let Some(bytes) = compressed_picture_bytes(image, ppi) {
            let new_len = bytes.len() as u64;
            after += new_len;
            changed += 1;
            replacements.push((image.id, std::sync::Arc::new(bytes)));
        } else {
            after += old_len;
        }
    }
    let result = json!({
        "pictures": targets.len(),
        "changed": changed,
        "before": before,
        "after": after,
        "saved": before.saturating_sub(after),
    });
    if replacements.is_empty() {
        return Ok(result);
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        for (id, data) in replacements {
            find_image(sh, id)?.data = data;
        }
        Ok(result)
    })
}

pub(super) fn picture_in_cell(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, image) = picture_param(s, p, "picture.placeInCell")?;
    let mime = validate_cell_picture(&image.data)?;
    let at = image.anchor.cell;
    let at = s.doc()?.wb.sheet(sheet).and_then(|sh| sh.merge_at(at)).map_or(at, |r| r.start);
    let picture = CellPicture { data: image.data.to_vec(), mime: mime.into(), alt: image.alt };
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        sh.images.retain(|i| i.id != image.id);
        sh.set_picture(at, std::sync::Arc::new(picture));
        cx.touch(sheet, at);
        Ok(json!({"cell": at.a1()}))
    })
}

pub(super) fn alt_text(s: &mut Session, p: &Json) -> Result<Json> {
    let chart_target = match str_param(p, "kind") {
        Some(k) => k.eq_ignore_ascii_case("chart"),
        None => u32_param(p, "id")
            .is_some_and(|id| s.doc().ok().and_then(|d| d.wb.active().map(|sh| sh.charts.iter().any(|c| c.id == id))).unwrap_or(false)),
    };
    if chart_target {
        let mut p = p.clone();
        p["kind"] = json!("chart");
        let (sheet, o) = object_param(s, &p, "object.altText")?;
        let Some(text) = str_param(&p, "text").map(str::trim).map(String::from) else {
            let alt = s.doc()?.wb.sheet(sheet).and_then(|sh| sh.charts.iter().find(|c| c.id == o.id)).map(|c| c.look.alt_text.clone());
            return Ok(json!({"text": alt}));
        };
        return edit(s, |cx| {
            let chart = cx.sheet_mut(sheet)?.charts.iter_mut().find(|c| c.id == o.id).ok_or_else(|| bad("object.altText", "no such chart"))?;
            chart.look.alt_text = text.clone();
            Ok(json!({"text": text}))
        });
    }
    let mut p = p.clone();
    p["kind"] = json!("image");
    let (sheet, o) = object_param(s, &p, "object.altText")?;
    let Some(text) = str_param(&p, "text").map(str::trim).map(String::from) else {
        let alt = s.doc()?.wb.sheet(sheet).and_then(|sh| sh.images.iter().find(|i| i.id == o.id)).map(|i| i.alt.clone());
        return Ok(json!({"text": alt}));
    };
    edit(s, |cx| {
        let image = cx.sheet_mut(sheet)?.images.iter_mut().find(|i| i.id == o.id).ok_or_else(|| bad("object.altText", "no such picture"))?;
        image.alt = text.clone();
        Ok(json!({"text": text}))
    })
}

pub(super) fn delete_object(s: &mut Session, p: &Json) -> Result<Json> {
    if let Some(ids) = ids_param(p, "object.delete")? {
        let kind = str_param(p, "kind")
            .and_then(ObjKind::parse)
            .ok_or_else(|| bad("object.delete", "kind must be chart, image, shape, slicer, equation or control"))?;
        let sheet = s.doc()?.wb.active_sheet();
        {
            let d = s.doc()?;
            let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
            for &id in &ids {
                if !sh.has_object(ObjRef::new(kind, id)) {
                    return Err(bad("object.delete", "no such object"));
                }
            }
        }
        crate::cmd::controls::check_objects_unlocked(s, sheet, kind, &ids)?;
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            for &id in &ids {
                sh.remove_object(ObjRef::new(kind, id));
            }
            Ok(json!({"deleted": ids}))
        });
    }
    let (sheet, o) = object_param(s, p, "object.delete")?;
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.remove_object(o);
        Ok(json!({"deleted": o}))
    })
}

pub(super) fn move_object(s: &mut Session, p: &Json) -> Result<Json> {
    if let Some(moves) = p.get("moves") {
        let moves = moves.as_array().ok_or_else(|| bad("object.move", "`moves` must be an array"))?;
        let kind = str_param(p, "kind")
            .and_then(ObjKind::parse)
            .ok_or_else(|| bad("object.move", "kind must be chart, image, shape, slicer, equation or control"))?;
        let sheet = s.doc()?.wb.active_sheet();
        let mut parsed = Vec::with_capacity(moves.len());
        for m in moves {
            let id = m
                .get("id")
                .and_then(Json::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(|| bad("object.move", "each move needs an `id`"))?;
            parsed.push((id, cell_param(s, m, "at")?, f64_param(m, "dx"), f64_param(m, "dy"), f64_param(m, "width"), f64_param(m, "height")));
        }
        {
            let d = s.doc()?;
            let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
            for &(id, ..) in &parsed {
                if !sh.has_object(ObjRef::new(kind, id)) {
                    return Err(bad("object.move", "no such object"));
                }
            }
        }
        let ids: Vec<u32> = parsed.iter().map(|m| m.0).collect();
        crate::cmd::controls::check_objects_unlocked(s, sheet, kind, &ids)?;
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            for &(id, at, dx, dy, width, height) in &parsed {
                let Some(a) = sh.object_anchor_mut(ObjRef::new(kind, id)) else { return Err(bad("object.move", "no such object")) };
                apply_anchor_move(a, at, dx, dy, width, height);
            }
            Ok(Json::Null)
        });
    }
    let (sheet, o) = object_param(s, p, "object.move")?;
    let at = cell_param(s, p, "at")?;
    let rotation = f64_param(p, "rotation").filter(|v| v.is_finite());
    if rotation.is_some() {
        let ink = s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.shapes.iter().any(|x| x.id == o.id && x.kind == ShapeKind::Ink));
        if o.kind != ObjKind::Shape || ink {
            return Err(bad("object.move", "only shapes other than ink rotate"));
        }
        if s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.is_protected()) {
            return Err(EngineError::Other(PROTECTED.into()));
        }
    }
    edit(s, |cx| {
        let Some(a) = cx.sheet_mut(sheet)?.object_anchor_mut(o) else { return Err(bad("object.move", "no such object")) };
        apply_anchor_move(a, at, f64_param(p, "dx"), f64_param(p, "dy"), f64_param(p, "width"), f64_param(p, "height"));
        if let Some(r) = rotation
            && let Some(shape) = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|x| x.id == o.id)
        {
            shape.rotation = r.rem_euclid(360.0) as f32;
        }
        Ok(Json::Null)
    })
}

fn ids_param(p: &Json, cmd: &str) -> Result<Option<Vec<u32>>> {
    match p.get("ids") {
        None => Ok(None),
        Some(Json::Array(a)) => {
            let ids = a
                .iter()
                .map(|v| v.as_u64().and_then(|x| u32::try_from(x).ok()).ok_or_else(|| bad(cmd, "`ids` must be an array of object ids")))
                .collect::<Result<Vec<_>>>()?;
            Ok(Some(ids))
        }
        Some(_) => Err(bad(cmd, "`ids` must be an array of object ids")),
    }
}

fn apply_anchor_move(a: &mut Anchor, at: Option<CellRef>, dx: Option<f64>, dy: Option<f64>, width: Option<f64>, height: Option<f64>) {
    if let Some(at) = at {
        a.cell = at;
    }
    if let Some(v) = dx {
        a.dx = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
    }
    if let Some(v) = dy {
        a.dy = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
    }
    if let Some(v) = width {
        a.width = v.clamp(1.0, size_cap(a.width)) as f32;
    }
    if let Some(v) = height {
        a.height = v.clamp(0.0, size_cap(a.height)) as f32;
    }
}

/// Sets an object's anchor mode (Excel's "Move and size with cells" / "Move but don't size with
/// cells" / "Don't move or size with cells"), so it follows — or ignores — its rows and columns
/// when the sheet is sorted or edited structurally.
pub(super) fn set_anchor_mode(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, o) = object_param(s, p, "object.setAnchorMode")?;
    let mode = anchor_mode_param(p).ok_or_else(|| bad("object.setAnchorMode", "mode must be moveAndSize, moveOnly or absolute"))?;
    edit(s, |cx| {
        let Some(a) = cx.sheet_mut(sheet)?.object_anchor_mut(o) else { return Err(bad("object.setAnchorMode", "no such object")) };
        a.mode = mode;
        Ok(json!({"mode": anchor_mode_name(mode)}))
    })
}
