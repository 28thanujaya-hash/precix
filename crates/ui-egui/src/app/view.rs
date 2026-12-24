use gridcraft_engine::model::Sheet;

use super::{CellRef, SheetApp, SheetView};

/// The view a sheet opens with: scrolled to the file's saved first visible cell (`topLeftCell`).
fn saved_sheet_view(sh: &Sheet) -> SheetView {
    if sh.view != gridcraft_engine::model::SheetViewMode::Normal {
        return SheetView::default();
    }
    let (fr, fc) = sh.freeze.unwrap_or((0, 0));
    let top = sh.view_top_left;
    let y = sh.row_top(top.row.max(fr)) - sh.row_top(fr);
    let x = sh.col_left(top.col.max(fc)) - sh.col_left(fc);
    SheetView { scroll: egui::vec2(x.max(0.0) as f32, y.max(0.0) as f32), split: None }
}

/// The scroll position a view scrolls with: the active split pane's origin when split.
fn effective_scroll(view: &SheetView) -> egui::Vec2 {
    view.split.as_ref().map_or(view.scroll, |s| {
        let (v, h) = s.active;
        s.origin(v, h)
    })
}

/// Moves the position [`effective_scroll`] reads.
fn set_effective_scroll(view: &mut SheetView, to: egui::Vec2) {
    if let Some(s) = view.split.as_mut() {
        let (v, h) = s.active;
        s.x[h] = to.x;
        s.y[v] = to.y;
    } else {
        view.scroll = to;
    }
}

impl SheetApp {
    /// The active workbook and sheet: what drafts, text boxes and picture targets belong to.
    pub fn view_key(&self) -> Option<(u64, usize)> {
        self.session.active().map(|d| (d.uid, d.wb.active_sheet()))
    }

    /// The active workbook and worksheet by identity, even when the tab order changes.
    pub(crate) fn sheet_key(&self) -> Option<(u64, u64)> {
        let doc = self.session.active()?;
        Some((doc.uid, doc.wb.active()?.uid.get()))
    }

    /// The active window and sheet: each window scrolls on its own.
    fn scroll_key(&self) -> Option<(u64, u64)> {
        Some((self.session.active_window()?, self.session.active()?.wb.active()?.uid.get()))
    }

    pub fn view(&self) -> SheetView {
        self.scroll_key().and_then(|k| self.views.get(&k).copied()).unwrap_or_else(|| self.saved_view())
    }

    pub fn view_mut(&mut self) -> Option<&mut SheetView> {
        let k = self.scroll_key()?;
        let saved = self.saved_view();
        Some(self.views.entry(k).or_insert(saved))
    }

    /// The view a sheet opens with: scrolled to the file's saved first visible cell (`topLeftCell`).
    fn saved_view(&self) -> SheetView {
        self.session.active().and_then(|d| d.wb.active()).map(saved_sheet_view).unwrap_or_default()
    }

    fn saved_view_for_window_sheet(&self, window: u64, sheet_uid: u64) -> SheetView {
        let Some(doc_uid) = self.session.window(window).map(|w| w.doc_uid) else { return SheetView::default() };
        let Some(doc) = self.session.documents().iter().find(|d| d.uid == doc_uid) else { return SheetView::default() };
        doc.wb.sheets.iter().find(|sh| sh.uid.get() == sheet_uid).map(|sh| saved_sheet_view(sh)).unwrap_or_default()
    }

    /// The two visible windows shown side by side, when they are still the only visible windows.
    pub fn side_by_side_windows(&self) -> Option<(u64, u64)> {
        let (a, b) = self.side_by_side?;
        if a == b || self.session.window(a).is_none() || self.session.window(b).is_none() {
            return None;
        }
        let visible: Vec<u64> = self.session.windows().iter().filter(|w| !w.hidden).map(|w| w.id).collect();
        (visible.len() == 2 && visible.contains(&a) && visible.contains(&b)).then_some((a, b))
    }

    /// Whether two windows are shown side by side.
    pub fn has_side_by_side(&self) -> bool {
        self.side_by_side_windows().is_some()
    }

    /// Whether View › Synchronous Scrolling is on.
    pub fn synchronous_scroll_on(&self) -> bool {
        self.synchronous_scroll
    }

    /// Forgets the side-by-side pair and leaves Synchronous Scrolling off once those two windows
    /// are no longer what is shown.
    pub(crate) fn prune_side_by_side(&mut self) {
        if self.side_by_side_windows().is_none() {
            self.side_by_side = None;
            self.synchronous_scroll = false;
        }
    }

    /// Carries a scroll made in the active window to the other side-by-side window by the same
    /// distance. View state only: no workbook edit, undo step or dirty mark.
    pub(crate) fn sync_scrolled_views(&mut self) {
        if !self.synchronous_scroll || !self.has_side_by_side() {
            if !self.sync_scroll_seen.is_empty() {
                self.sync_scroll_seen.clear();
            }
            if !self.sync_scroll_ignore.is_empty() {
                self.sync_scroll_ignore.clear();
            }
            return;
        }
        let Some((window, sheet_uid)) = self.scroll_key() else { return };
        let current = self.view();
        let previous = self.sync_scroll_seen.insert((window, sheet_uid), current);
        if self.sync_scroll_ignore.remove(&(window, sheet_uid)) {
            return;
        }
        let Some(before) = previous else { return };
        let delta = match (before.split.as_ref(), current.split.as_ref()) {
            (None, None) => current.scroll - before.scroll,
            (Some(old), Some(new)) if old.key == new.key && old.active == new.active => effective_scroll(&current) - effective_scroll(&before),
            // A split created, removed or switched to another pane is not a scroll.
            _ => return,
        };
        if delta == egui::Vec2::ZERO {
            return;
        }
        let Some((a, b)) = self.side_by_side_windows() else { return };
        let other = if window == a {
            b
        } else if window == b {
            a
        } else {
            return;
        };
        let Some(other_sheet_uid) = self.session.window_sheet_uid(other) else { return };
        let key = (other, other_sheet_uid);
        let mut target = self.views.get(&key).copied().unwrap_or_else(|| self.saved_view_for_window_sheet(other, other_sheet_uid));
        let next = (effective_scroll(&target) + delta).max(egui::Vec2::ZERO);
        set_effective_scroll(&mut target, next);
        self.views.insert(key, target);
        self.sync_scroll_ignore.insert(key);
    }

    /// Hands the active document's scroll positions (first visible cell per sheet) and active
    /// cell to the engine so a save writes them (`sheetView topLeftCell`). Normal view only:
    /// Page Layout view scrolls over pages, not cells.
    pub fn store_view_state(&mut self) {
        let window = self.session.active_window();
        let Some(d) = self.session.active_mut() else { return };
        let mut tops = Vec::new();
        for (si, sh) in d.wb.sheets.iter().enumerate() {
            let Some(v) =
                window.and_then(|w| self.views.get(&(w, sh.uid.get()))).filter(|_| sh.view == gridcraft_engine::model::SheetViewMode::Normal)
            else {
                continue;
            };
            let (fr, fc) = sh.freeze.unwrap_or((0, 0));
            // A hair past the edge so a row that starts exactly at the scroll offset is the one found.
            let row = sh.row_at(sh.row_top(fr) + v.scroll.y.max(0.0) as f64 + 0.01);
            let col = sh.col_at(sh.col_left(fc) + v.scroll.x.max(0.0) as f64 + 0.01);
            tops.push((si, CellRef::new(row, col)));
        }
        d.store_view(&tops);
    }

    /// Drops the scroll positions of windows that have closed: window ids are never reused.
    pub(super) fn prune_views(&mut self) {
        let session = &self.session;
        self.views.retain(|&(w, _), _| session.window(w).is_some());
        self.sync_scroll_seen.retain(|&(w, _), _| session.window(w).is_some());
        self.sync_scroll_ignore.retain(|&(w, _)| session.window(w).is_some());
    }
}
