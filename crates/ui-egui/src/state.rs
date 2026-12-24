use gridcraft_engine::model::Sheet;

/// Per-sheet view state (scroll position in sheet points).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SheetView {
    pub scroll: egui::Vec2,
    /// The split-pane scroll positions: the top and bottom rows and the left and right columns.
    pub split: Option<SplitScroll>,
}

/// Split-pane scroll state, tied to the split layout it was made for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitScroll {
    pub key: SplitKey,
    /// The horizontal scroll position of the left and right pane columns, in sheet points.
    pub x: [f32; 2],
    /// The vertical scroll position of the top and bottom pane rows, in sheet points.
    pub y: [f32; 2],
    pub active: (usize, usize),
}

impl SplitScroll {
    pub fn origin(&self, v: usize, h: usize) -> egui::Vec2 {
        egui::vec2(self.x[h.min(1)], self.y[v.min(1)])
    }
}

/// The split layout a [`SplitScroll`] belongs to: the pane sizes and the scrolling pane's
/// top-left cell. Changing the split through the command makes a new key, resetting pane scrolls.
pub type SplitKey = (u64, u64, Option<(u32, u32)>);

impl SheetView {
    /// The key of a sheet's split layout, or `None` when the sheet is not split.
    pub fn split_key(sh: &Sheet) -> Option<SplitKey> {
        let sp = sh.split_pane.as_ref()?;
        let x = sp.x.filter(|v| v.is_finite() && *v > 0.0).map(f64::to_bits).unwrap_or(0);
        let y = sp.y.filter(|v| v.is_finite() && *v > 0.0).map(f64::to_bits).unwrap_or(0);
        if x == 0 && y == 0 {
            return None;
        }
        Some((x, y, sp.top_left.map(|c| (c.row, c.col))))
    }
}

/// Severity of a notice shown in the info bar under the ribbon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Info,
    Warning,
}

/// An answer to the Save Changes question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveAnswer {
    Save,
    DontSave,
    Cancel,
}

/// How a save held back for an answer goes on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SaveRequest {
    /// The save command as it was run (`file.save` or `file.saveAs`, with its params).
    Command { id: String, params: serde_json::Value },
    /// Deliver an XLSX through the browser, keeping the initiating action through a loss prompt.
    Download { save_as: bool },
}

/// What follows a save once it has written the workbook.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AfterSave {
    /// Close the workbook (Save Changes asked while closing it).
    pub close: bool,
    /// Then go on quitting.
    pub quit: bool,
}

/// A save that waits for the answer to what it would lose: all the question is about, so
/// answering it never acts on whatever happens to be active, or on what the question became.
#[derive(Clone, Debug)]
pub(crate) struct PendingSave {
    /// The workbook that asked (its document uid).
    pub doc: u64,
    pub request: SaveRequest,
    /// The file a Save without a path of its own writes: the workbook's file when it asked. Should
    /// the workbook's file change before the answer, the question is asked again for the new one.
    pub destination: Option<String>,
    /// Exactly what the user is asked about.
    pub losses: gridcraft_engine::cmd::file::SaveLosses,
    pub after: AfterSave,
}

/// An answer to the question a save that would lose something asks first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveLossAnswer {
    /// Save in the format asked for, without what it can't keep.
    Anyway,
    /// Save as a GridCraft workbook (.json), which keeps it.
    Json,
    Cancel,
}

/// One open window, as View › Switch Windows and the macOS Window menu list it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenWindow {
    /// The window's id, the `window` param of `view.switchWindows`.
    pub window: u64,
    /// Its workbook's `DocState::uid`.
    pub doc: u64,
    pub title: String,
    pub dirty: bool,
    pub active: bool,
}

impl OpenWindow {
    /// The title ("Book1", or "Book1:2" for a workbook's second window), with a bullet after it
    /// while the workbook has unsaved changes.
    pub fn label(&self) -> String {
        if self.dirty { format!("{} •", self.title) } else { self.title.clone() }
    }
}
