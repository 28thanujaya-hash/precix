//! Draw › Ink Replay: a screen-only playback of the active sheet's ink strokes.

use gridcraft_engine::model::ShapeKind;

use crate::SheetApp;

/// Time one stroke takes to play back.
const STROKE_SECONDS: f64 = 0.6;
/// The whole replay lasts at most this long, however many strokes there are.
const MAX_SECONDS: f64 = 6.0;

/// The replay in progress, kept in the app's UI state and never in the workbook.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Replay {
    doc: u64,
    sheet: u64,
    revision: u64,
    started: f64,
    duration: f64,
}

impl Replay {
    /// Starts replaying the active sheet's ink at egui time `now`, or `None` when there is no ink.
    pub(crate) fn start(app: &SheetApp, now: f64) -> Option<Self> {
        if app.ui.hide_ink {
            return None;
        }
        let d = app.session.active()?;
        let sh = d.wb.active()?;
        let strokes = sh.shapes.iter().filter(|s| s.kind == ShapeKind::Ink).count();
        if strokes == 0 {
            return None;
        }
        Some(Self {
            doc: d.uid,
            sheet: sh.uid.get(),
            revision: d.revision,
            started: now,
            duration: (strokes as f64 * STROKE_SECONDS).min(MAX_SECONDS),
        })
    }

    /// Whether the replay still belongs to the sheet shown and nothing has changed it.
    fn still_valid(self, app: &SheetApp) -> bool {
        if app.ui.hide_ink || app.editor.is_some() || app.text_box_editor.is_some() {
            return false;
        }
        let Some(d) = app.session.active() else { return false };
        let Some(sh) = d.wb.active() else { return false };
        d.uid == self.doc && sh.uid.get() == self.sheet && d.revision == self.revision
    }

    fn elapsed(self, now: f64) -> f64 {
        (now - self.started).max(0.0)
    }

    fn finished(self, now: f64) -> bool {
        self.elapsed(now) >= self.duration
    }
}

/// Stops a replay that has finished or no longer applies, and asks for repaint only while playing.
pub(crate) fn tick(app: &mut SheetApp, ctx: &egui::Context, now: f64) {
    let Some(replay) = app.ink_replay else { return };
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) || !replay.still_valid(app) || replay.finished(now) {
        app.ink_replay = None;
        return;
    }
    ctx.request_repaint();
}

/// How far through its own path stroke `index` of `count` is at egui time `now`.
pub(crate) fn stroke_progress(replay: Replay, now: f64, index: usize, count: usize) -> f32 {
    if count == 0 {
        return 1.0;
    }
    let per_stroke = replay.duration / count as f64;
    ((replay.elapsed(now) / per_stroke) - index as f64).clamp(0.0, 1.0) as f32
}

/// The part of a stroke's path visible at `progress` (0..=1), growing point by point.
pub(crate) fn partial_points(points: &[[f32; 2]], progress: f32) -> Vec<[f32; 2]> {
    if progress <= 0.0 || points.len() < 2 {
        return Vec::new();
    }
    if progress >= 1.0 {
        return points.to_vec();
    }
    let segments = (points.len() - 1) as f32;
    let exact = progress * segments;
    let complete = exact.floor() as usize;
    let frac = exact - complete as f32;
    let mut out = points[..=complete.min(points.len() - 1)].to_vec();
    if frac > 0.0
        && complete + 1 < points.len()
        && let [Some(a), Some(b)] = [points.get(complete), points.get(complete + 1)]
    {
        out.push([a[0] + (b[0] - a[0]) * frac, a[1] + (b[1] - a[1]) * frac]);
    }
    out
}
