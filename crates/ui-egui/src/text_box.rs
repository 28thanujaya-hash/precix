//! In-place editing of a text box. The draft becomes one undoable engine command.

use egui::{Color32, FontId, Key, Modifiers, Rect, TextEdit};
use gridcraft_engine::{Mode, model::ShapeKind};
use serde_json::json;

use crate::{SheetApp, grid::Geo, theme};

#[derive(Clone, Debug)]
pub struct EditState {
    pub id: u32,
    pub text: String,
    uid: u64,
    sheet: usize,
    original: String,
    request_focus: bool,
    rect: Option<Rect>,
}

/// Returns the stable id for the text-box editor.
pub(crate) fn editor_id() -> egui::Id {
    egui::Id::unique("gridcraft.text_box_editor")
}

impl SheetApp {
    pub fn begin_text_box_edit(&mut self, id: u32) -> bool {
        if !self.commit_edit(0, 0, false, false) {
            return false;
        }
        if let Err(e) = self.commit_text_box_edit() {
            self.message = Some(("Text Box".into(), crate::clean_error(&e)));
            return false;
        }
        let Some(d) = self.session.active() else { return false };
        let Some(sh) = d.wb.active() else { return false };
        let Some(shape) = sh.shapes.iter().find(|s| s.id == id && matches!(s.kind, ShapeKind::TextBox | ShapeKind::WordArt)) else {
            return false;
        };
        // shape.setText refuses edits on a protected sheet; don't open an editor that can't commit.
        if sh.is_protected() {
            self.message = Some(("Text Box".into(), "This cell or chart is on a protected sheet, so it can't be changed.".into()));
            return false;
        }
        self.text_box_editor = Some(EditState {
            id,
            text: shape.text.clone(),
            uid: d.uid,
            sheet: d.wb.active_sheet(),
            original: shape.text.clone(),
            request_focus: true,
            rect: None,
        });
        self.selected_ink.clear();
        self.selected_object = Some(gridcraft_engine::model::ObjRef::new(gridcraft_engine::model::ObjKind::Shape, id));
        self.grid.drag = crate::grid::Drag::None;
        self.grid.drag_select = false;
        self.session.mode = Mode::Edit;
        true
    }

    pub fn commit_text_box_edit(&mut self) -> Result<(), String> {
        let Some(ed) = self.text_box_editor.take() else { return Ok(()) };
        let result = if self.view_key() != Some((ed.uid, ed.sheet)) {
            Err("The text box's worksheet is no longer active.".into())
        } else if ed.text == ed.original {
            Ok(())
        } else {
            // Call the engine directly: app.run flushes this draft before saving/switching.
            self.session.run("shape.setText", json!({"id": ed.id, "text": ed.text})).map(|_| ())
        };
        match result {
            Ok(()) => {
                self.session.mode = Mode::Ready;
                self.after_engine();
                Ok(())
            }
            Err(e) => {
                self.text_box_editor = Some(ed);
                Err(e)
            }
        }
    }

    pub fn cancel_text_box_edit(&mut self) {
        self.text_box_editor = None;
        self.session.mode = Mode::Ready;
    }

    pub(crate) fn editing_text_box(&self, id: u32) -> bool {
        self.text_box_editor.as_ref().is_some_and(|ed| ed.id == id && self.view_key() == Some((ed.uid, ed.sheet)))
    }
}

/// Resolve outside clicks before the ribbon/tabs can save or switch the workbook.
pub(crate) fn before_ui(app: &mut SheetApp, ctx: &egui::Context) {
    let Some(ed) = &app.text_box_editor else { return };
    if crate::framework::consume_escape(ctx) {
        app.cancel_text_box_edit();
        ctx.memory_mut(|m| m.surrender_focus(editor_id()));
        return;
    }
    let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| ed.rect.is_none_or(|r| !r.contains(p))));
    if outside {
        match app.commit_text_box_edit() {
            Ok(()) => ctx.memory_mut(|m| m.surrender_focus(editor_id())),
            Err(e) => app.message = Some(("Text Box".into(), crate::clean_error(&e))),
        }
    }
}

pub(crate) fn contains_pointer(app: &SheetApp, ctx: &egui::Context) -> bool {
    app.text_box_editor.as_ref().and_then(|ed| ed.rect).is_some_and(|r| ctx.input(|i| i.pointer.hover_pos().is_some_and(|p| r.contains(p))))
}

/// Draws the text-box editor with focus/caret state, save shortcuts, scrolling/clipping, and clears editing mode when the shape is gone.
pub(crate) fn show(app: &mut SheetApp, ui: &mut egui::Ui, geo: &Geo, sh: &gridcraft_engine::model::Sheet) {
    let Some(mut ed) = app.text_box_editor.take() else { return };
    if app.view_key() != Some((ed.uid, ed.sheet)) {
        app.text_box_editor = Some(ed);
        return;
    }
    let Some(shape) = sh.shapes.iter().find(|s| s.id == ed.id && matches!(s.kind, ShapeKind::TextBox | ShapeKind::WordArt)) else {
        app.session.mode = Mode::Ready;
        return;
    };
    let save = ui.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S) {
            Some("file.saveAs")
        } else if i.consume_key(Modifiers::COMMAND, Key::S) {
            Some("file.save")
        } else {
            None
        }
    });
    let id = editor_id();
    let panes: Vec<((usize, usize), Geo)> = if geo.split.is_some() {
        geo.split_panes().into_iter().filter_map(|(v, h, _)| geo.pane_geo(v, h).map(|pg| ((v, h), pg))).collect()
    } else {
        vec![((0, 0), geo.clone())]
    };
    let mut bounds: Option<Rect> = None;
    let mut focus_pending = ed.request_focus;
    let box_rect = |pg: &Geo| pg.mirror_rect(crate::chartview::anchor_rect(pg, sh, &shape.anchor).shrink(4.0).intersect(pg.cells));
    // One pane holds the editor the keyboard knows by `editor_id`: the active one when the box shows there.
    let shown = |(_, pg): &&((usize, usize), Geo)| box_rect(pg).is_positive();
    let main = panes.iter().filter(shown).find(|(at, _)| *at == geo.split_active).or_else(|| panes.iter().find(shown)).map(|(at, _)| *at);
    for (n, (at, pg)) in panes.iter().enumerate() {
        let rect = box_rect(pg);
        if !rect.is_positive() {
            continue;
        }
        bounds = Some(bounds.map_or(rect, |u| u.union(rect)));
        let is_main = main == Some(*at);
        let pane_id = if is_main { id } else { id.with(n) };
        if focus_pending && is_main {
            egui::text_edit::TextEditState::default().store(ui.ctx(), pane_id);
        }
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt(pane_id).max_rect(rect));
        child.set_clip_rect(rect);
        egui::ScrollArea::vertical().id_salt(pane_id).max_height(rect.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            let response = ui
                .add(
                    TextEdit::multiline(&mut ed.text)
                        .id(pane_id)
                        .font(FontId::new(
                            // WordArt is edited at its own size (clamped so the box stays usable).
                            if shape.kind == ShapeKind::WordArt {
                                shape.format.font_size.map_or(14.0, |pt| (pt * 96.0 / 72.0).clamp(8.0, 200.0))
                            } else {
                                14.0
                            } * pg.z,
                            egui::FontFamily::Name(theme::CELL.into()),
                        ))
                        .text_color(Color32::BLACK)
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::ZERO)
                        .desired_width(rect.width())
                        .desired_rows(1)
                        // shape.setText's limit (a cell's).
                        .char_limit(32_767)
                        .min_size(rect.size())
                        .lock_focus(true),
                )
                .accessible_name(app.ui.language.tr("Text Box"));
            if focus_pending && is_main {
                response.request_focus();
                focus_pending = false;
                ed.request_focus = false;
            }
        });
    }
    ed.rect = bounds;
    if bounds.is_none() {
        app.text_box_editor = Some(ed);
        if let Some(command) = save {
            app.run_or_alert(command, json!({}));
        }
        return;
    }
    app.text_box_editor = Some(ed);
    if let Some(command) = save {
        app.run_or_alert(command, json!({}));
    }
}
