use super::{Arc, COL_HEADER_H, CellRef, DISPLAY_SCALE, LineIndex, MAX_COLS, MAX_ROWS, Pos2, RangeRef, Rect, Sheet, pos2, vec2};

/// A split window: the sheet-space size of the top/left panes and which axes are split.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitGeometry {
    /// Width of the left pane and height of the top pane in unzoomed sheet points (96 dpi).
    pub x_px: f32,
    pub y_px: f32,
    pub has_x: bool,
    pub has_y: bool,
}

/// Geometry of the grid for one frame (handles zoom and frozen panes).
#[derive(Clone)]
pub struct Geo {
    pub rect: Rect,
    pub cells: Rect,
    pub z: f32,
    pub header_w: f32,
    pub header_h: f32,
    /// The outline bands (grouped rows / columns): left of the row headers and above the column
    /// headers; 0 without an outline (see `outline`).
    pub band_w: f32,
    pub band_h: f32,
    pub row_outline: Arc<crate::outline::Axis>,
    pub col_outline: Arc<crate::outline::Axis>,
    pub fr: u32,
    pub fc: u32,
    pub frozen_w: f32,
    pub frozen_h: f32,
    pub scroll: egui::Vec2,
    /// Sheet Right-to-Left: everything is laid out left-to-right as usual (these "logical"
    /// coordinates are what `x`, `cell_rect`, `col_at`… return) and mirrored across `rect`'s
    /// vertical centre line on screen: painted shapes by `mirror_painted`, widgets by
    /// `mirror_rect`/`mirror_pos`, and pointer input back by `mirror_pos` (an involution).
    pub rtl: bool,
    /// Prefix sums over custom row heights / column widths, from [`SheetLines`].
    pub(super) ri: std::sync::Arc<LineIndex>,
    pub(super) ci: std::sync::Arc<LineIndex>,
    /// The sheet's used range, from [`SheetLines`].
    pub(super) used: Option<RangeRef>,
    /// Page Layout view: cells sit on pages (`scroll` is then in page-layout units).
    pub paper: Option<Arc<gridcraft_engine::paper::PageGrid>>,
    /// Normal view split panes, when the sheet has an unfrozen split.
    pub split: Option<SplitGeometry>,
    /// The horizontal sheet point shown at the left of the left/right pane columns.
    pub split_origins_x: [f32; 2],
    /// The vertical sheet point shown at the top of the top/bottom pane rows.
    pub split_origins_y: [f32; 2],
    /// The pane the selection and keyboard work in: (top/bottom, left/right).
    pub split_active: (usize, usize),
}

/// The parts of the grid's geometry that depend on the sheet alone: where each row and column
/// starts, and the row and column outlines. Building them walks every row and column that has a
/// size, a style or an outline level (a million rows in a file whose filter hides most of them),
/// so the grid keeps them while the sheet stays the same (`show::sheet_lines`).
#[derive(Clone)]
pub struct SheetLines {
    pub(super) ri: Arc<LineIndex>,
    pub(super) ci: Arc<LineIndex>,
    pub(super) row_outline: Arc<crate::outline::Axis>,
    pub(super) col_outline: Arc<crate::outline::Axis>,
    /// The sheet's used range (it walks every stored row): how far the scrollbars reach.
    pub(super) used: Option<RangeRef>,
}

impl SheetLines {
    pub fn of(sh: &Sheet) -> SheetLines {
        SheetLines {
            ri: Arc::new(LineIndex::new(&sh.rows, sh.default_row_height, MAX_ROWS)),
            ci: Arc::new(LineIndex::new(&sh.cols, sh.default_col_width, MAX_COLS)),
            row_outline: Arc::new(crate::outline::Axis::of(sh, true)),
            col_outline: Arc::new(crate::outline::Axis::of(sh, false)),
            used: sh.used_range(),
        }
    }
}

/// The split layout of `sh` and the scroll origin each pane starts at (left/top panes at the
/// sheet's origin, right/bottom panes at the split cell's top-left corner).
fn split_state(sh: &Sheet) -> (Option<SplitGeometry>, [f32; 2], [f32; 2], (usize, usize)) {
    let zero = [0.0; 2];
    let Some(sp) = sh.split_pane.as_ref() else { return (None, zero, zero, (0, 0)) };
    let x_px = sp.x.filter(|v| v.is_finite() && *v > 0.0).map(|v| (v / 15.0) as f32);
    let y_px = sp.y.filter(|v| v.is_finite() && *v > 0.0).map(|v| (v / 15.0) as f32);
    if x_px.is_none() && y_px.is_none() {
        return (None, zero, zero, (0, 0));
    }
    let has_x = x_px.is_some();
    let has_y = y_px.is_some();
    let x_px = x_px.unwrap_or(0.0);
    let y_px = y_px.unwrap_or(0.0);
    let right_x = if has_x { sp.top_left.filter(|c| c.col > 0).map(|c| sh.col_left(c.col) as f32).unwrap_or(x_px) } else { 0.0 };
    let bottom_y = if has_y { sp.top_left.filter(|c| c.row > 0).map(|c| sh.row_top(c.row) as f32).unwrap_or(y_px) } else { 0.0 };
    let active = (if has_y { 1 } else { 0 }, if has_x { 1 } else { 0 });
    (Some(SplitGeometry { x_px, y_px, has_x, has_y }), [0.0, right_x], [0.0, bottom_y], active)
}

impl Geo {
    pub fn new(sh: &Sheet, rect: Rect, scroll: egui::Vec2) -> Geo {
        Geo::with_lines(sh, rect, scroll, &SheetLines::of(sh))
    }
    /// [`Geo::new`] with the sheet's `lines` already built (`SheetLines::of(sh)`).
    pub fn with_lines(sh: &Sheet, rect: Rect, scroll: egui::Vec2, lines: &SheetLines) -> Geo {
        let zoom = (sh.zoom as f32 / 100.0).clamp(0.1, 4.0);
        let z = zoom * DISPLAY_SCALE;
        let header_h = if sh.show_headings { (COL_HEADER_H * zoom.max(0.75)).round() } else { 0.0 };
        let ri = lines.ri.clone();
        let ci = lines.ci.clone();
        let last_row = ri.at((scroll.y + rect.height() / z) as f64 + 200.0) + 1;
        let digits = (last_row as f32).log10().floor() as i32 + 1;
        let header_w = if sh.show_headings { ((digits.max(2) as f32 * 7.0 + 14.0) * zoom.max(0.75)).round() } else { 0.0 };
        let (split, split_origins_x, split_origins_y, split_active) = split_state(sh);
        let (fr, fc) = if split.is_some() { (0, 0) } else { sh.freeze.unwrap_or((0, 0)) };
        let frozen_w = (ci.start(fc) as f32) * z;
        let frozen_h = (ri.start(fr) as f32) * z;
        let row_outline = lines.row_outline.clone();
        let col_outline = lines.col_outline.clone();
        // Show Outline Symbols off: no bands (the outline's hidden lines stay hidden).
        let symbols = sh.show_outline_symbols;
        let mut band_w = if symbols { crate::outline::band(row_outline.levels, zoom) } else { 0.0 };
        let mut band_h = if symbols { crate::outline::band(col_outline.levels, zoom) } else { 0.0 };
        // Without headings the level buttons still need a corner to sit in.
        if symbols && row_outline.levels > 0 && header_h == 0.0 {
            band_h = band_h.max(crate::outline::lane(zoom) + 3.0);
        }
        if symbols && col_outline.levels > 0 && header_w == 0.0 {
            band_w = band_w.max(crate::outline::lane(zoom) + 3.0);
        }
        let cells = Rect::from_min_max(pos2(rect.left() + band_w + header_w, rect.top() + band_h + header_h), rect.max);
        Geo {
            rect,
            cells,
            z,
            header_w,
            header_h,
            band_w,
            band_h,
            row_outline,
            col_outline,
            fr,
            fc,
            frozen_w,
            frozen_h,
            scroll,
            rtl: sh.right_to_left,
            ri,
            ci,
            used: lines.used,
            paper: None,
            split,
            split_origins_x,
            split_origins_y,
            split_active,
        }
    }
    /// Left edge of the row headers (right of the outline band).
    pub fn head_left(&self) -> f32 {
        self.cells.left() - self.header_w
    }
    /// Top edge of the column headers (below the outline band).
    pub fn head_top(&self) -> f32 {
        self.cells.top() - self.header_h
    }
    /// Page Layout view geometry: `rect` excludes the rulers; cells are drawn at the print scale
    /// on pages laid out by `grid`; frozen panes don't apply (as in Excel).
    pub fn paged(sh: &Sheet, rect: Rect, scroll: egui::Vec2, grid: Arc<gridcraft_engine::paper::PageGrid>) -> Geo {
        Geo::paged_with_lines(sh, rect, scroll, grid, &SheetLines::of(sh))
    }
    /// [`Geo::paged`] with the sheet's `lines` already built.
    pub fn paged_with_lines(sh: &Sheet, rect: Rect, scroll: egui::Vec2, grid: Arc<gridcraft_engine::paper::PageGrid>, lines: &SheetLines) -> Geo {
        let mut g = Geo::with_lines(sh, rect, scroll, lines);
        let zoom = (sh.zoom as f32 / 100.0).clamp(0.1, 4.0);
        g.z = zoom * DISPLAY_SCALE * grid.scale.clamp(0.1, 4.0);
        (g.fr, g.fc, g.frozen_w, g.frozen_h) = (0, 0, 0.0, 0.0);
        g.split = None;
        g.paper = Some(grid);
        g
    }
    /// The point is over cells (in Page Layout view: on a page, inside its margins).
    pub fn in_cells(&self, p: Pos2) -> bool {
        if !self.cells.contains(p) {
            return false;
        }
        match &self.paper {
            Some(pg) => pg.on_cells(
                self.scroll.x as f64 + ((p.x - self.cells.left()) / self.z) as f64,
                self.scroll.y as f64 + ((p.y - self.cells.top()) / self.z) as f64,
            ),
            None => true,
        }
    }
    /// Scroll offset (in `scroll` units) at which `row` reaches the top of the scrolled area.
    pub fn scroll_top_of(&self, _sh: &Sheet, row: u32) -> f32 {
        match &self.paper {
            Some(pg) => pg.row_y(row) as f32,
            None => (self.ri.start(row) - self.ri.start(self.fr)) as f32,
        }
    }
    /// Scroll offset (in `scroll` units) at which `col` reaches the left of the scrolled area.
    pub fn scroll_left_of(&self, _sh: &Sheet, col: u32) -> f32 {
        match &self.paper {
            Some(pg) => pg.col_x(col) as f32,
            None => (self.ci.start(col) - self.ci.start(self.fc)) as f32,
        }
    }
    /// Screen x for a logical x (and back): identity unless the sheet is right-to-left.
    pub fn mirror_x(&self, x: f32) -> f32 {
        if self.rtl { self.rect.left() + self.rect.right() - x } else { x }
    }
    pub fn mirror_pos(&self, p: Pos2) -> Pos2 {
        pos2(self.mirror_x(p.x), p.y)
    }
    pub fn mirror_rect(&self, r: Rect) -> Rect {
        if self.rtl { Rect::from_min_max(pos2(self.mirror_x(r.right()), r.top()), pos2(self.mirror_x(r.left()), r.bottom())) } else { r }
    }
    /// The screen x of the vertical split line, when this sheet is split vertically.
    pub fn split_x(&self) -> Option<f32> {
        let sp = self.split.as_ref()?;
        sp.has_x.then(|| (self.cells.left() + sp.x_px * self.z).clamp(self.cells.left(), self.cells.right()))
    }
    /// The screen y of the horizontal split line, when this sheet is split horizontally.
    pub fn split_y(&self) -> Option<f32> {
        let sp = self.split.as_ref()?;
        sp.has_y.then(|| (self.cells.top() + sp.y_px * self.z).clamp(self.cells.top(), self.cells.bottom()))
    }
    /// The screen rectangles of the split panes, top-left first (only panes that exist).
    pub fn split_panes(&self) -> Vec<(usize, usize, Rect)> {
        let Some(sp) = self.split.as_ref() else { return Vec::new() };
        let mut out = Vec::new();
        for v in 0..=(if sp.has_y { 1 } else { 0 }) {
            for h in 0..=(if sp.has_x { 1 } else { 0 }) {
                if let Some(r) = self.split_pane_rect(v, h) {
                    out.push((v, h, r));
                }
            }
        }
        out
    }
    pub fn split_pane_rect(&self, v: usize, h: usize) -> Option<Rect> {
        let sp = self.split.as_ref()?;
        if (v == 1 && !sp.has_y) || (h == 1 && !sp.has_x) || v > 1 || h > 1 {
            return None;
        }
        let (x0, x1) = match (self.split_x(), h) {
            (Some(x), 0) => (self.cells.left(), x),
            (Some(x), _) => (x, self.cells.right()),
            (None, _) => (self.cells.left(), self.cells.right()),
        };
        let (y0, y1) = match (self.split_y(), v) {
            (Some(y), 0) => (self.cells.top(), y),
            (Some(y), _) => (y, self.cells.bottom()),
            (None, _) => (self.cells.top(), self.cells.bottom()),
        };
        Some(Rect::from_min_max(pos2(x0, y0), pos2(x1, y1)))
    }
    /// The split pane a logical point lies in.
    pub fn pane_at(&self, p: Pos2) -> Option<(usize, usize)> {
        let sp = self.split.as_ref()?;
        if !self.cells.contains(p) {
            return None;
        }
        let v = if sp.has_y && self.split_y().is_some_and(|y| p.y >= y) { 1 } else { 0 };
        let h = if sp.has_x && self.split_x().is_some_and(|x| p.x >= x) { 1 } else { 0 };
        Some((v, h))
    }
    /// The geometry of the split pane under `p`, or the whole grid when it is not split.
    pub fn at_point(&self, p: Pos2) -> Geo {
        if self.split.is_some()
            && let Some((v, h)) = self.pane_at(p)
            && let Some(g) = self.pane_geo(v, h)
        {
            return g;
        }
        self.clone()
    }
    /// The two split bars (vertical, horizontal) as narrow hit rectangles in the cells.
    pub fn split_bars(&self) -> (Option<Rect>, Option<Rect>) {
        let v = self.split_x().map(|x| Rect::from_min_max(pos2(x - 3.0, self.cells.top()), pos2(x + 3.0, self.cells.bottom())));
        let h = self.split_y().map(|y| Rect::from_min_max(pos2(self.cells.left(), y - 3.0), pos2(self.cells.right(), y + 3.0)));
        (v, h)
    }
    /// A geometry for one split pane: its cells are clipped to the pane and its coordinate system
    /// starts at that pane's own scroll origin, as a normal scrolling grid with no frozen band.
    pub fn pane_geo(&self, v: usize, h: usize) -> Option<Geo> {
        self.split.as_ref()?;
        let clip = self.split_pane_rect(v, h)?;
        let origin = vec2(self.split_origins_x[h.min(1)], self.split_origins_y[v.min(1)]);
        let mut g = self.clone();
        g.cells = clip;
        g.fr = 0;
        g.fc = 0;
        g.frozen_w = 0.0;
        g.frozen_h = 0.0;
        g.scroll = origin;
        g.split = None;
        Some(g)
    }
    fn active_pane_geo(&self) -> Option<Geo> {
        if self.split.is_none() {
            return None;
        }
        let (v, h) = self.split_active;
        self.pane_geo(v, h).or_else(|| self.pane_geo(0, 0))
    }
    fn split_pane_showing(&self, sh: &Sheet, c: CellRef) -> Option<(usize, usize)> {
        self.split.as_ref()?;
        let shows = |v: usize, h: usize| -> bool {
            let Some(g) = self.pane_geo(v, h) else { return false };
            let (r0, r1) = g.scroll_rows(sh);
            let (c0, c1) = g.scroll_cols(sh);
            c.row >= r0 && c.row <= r1 && c.col >= c0 && c.col <= c1
        };
        if shows(self.split_active.0, self.split_active.1) {
            return Some(self.split_active);
        }
        self.split_panes().into_iter().find_map(|(v, h, _)| shows(v, h).then_some((v, h)))
    }
    fn split_pane_for_col(&self, sh: &Sheet, col: u32) -> Option<(usize, usize)> {
        self.split.as_ref()?;
        let shows = |v: usize, h: usize| -> bool {
            let Some(g) = self.pane_geo(v, h) else { return false };
            let (c0, c1) = g.scroll_cols(sh);
            col >= c0 && col <= c1
        };
        if shows(self.split_active.0, self.split_active.1) {
            return Some(self.split_active);
        }
        self.split_panes().into_iter().find_map(|(v, h, _)| shows(v, h).then_some((v, h)))
    }
    fn split_pane_for_row(&self, sh: &Sheet, row: u32) -> Option<(usize, usize)> {
        self.split.as_ref()?;
        let shows = |v: usize, h: usize| -> bool {
            let Some(g) = self.pane_geo(v, h) else { return false };
            let (r0, r1) = g.scroll_rows(sh);
            row >= r0 && row <= r1
        };
        if shows(self.split_active.0, self.split_active.1) {
            return Some(self.split_active);
        }
        self.split_panes().into_iter().find_map(|(v, h, _)| shows(v, h).then_some((v, h)))
    }
    /// On-screen rectangle of a cell (`cell_rect` mirrored for right-to-left sheets).
    pub fn screen_cell_rect(&self, sh: &Sheet, c: CellRef) -> Rect {
        self.mirror_rect(self.cell_rect(sh, c))
    }
    pub fn x(&self, _sh: &Sheet, col: u32) -> f32 {
        if self.split.is_some() {
            let pane = self.split_pane_for_col(_sh, col).or(Some(self.split_active));
            if let Some((v, h)) = pane
                && let Some(g) = self.pane_geo(v, h)
            {
                return g.x(_sh, col);
            }
        }
        if let Some(pg) = &self.paper {
            return self.cells.left() + (pg.col_x(col) - self.scroll.x as f64) as f32 * self.z;
        }
        if col < self.fc {
            self.cells.left() + self.ci.start(col) as f32 * self.z
        } else {
            self.cells.left() + self.frozen_w + (self.ci.start(col) as f32 - self.ci.start(self.fc) as f32 - self.scroll.x) * self.z
        }
    }
    pub fn y(&self, _sh: &Sheet, row: u32) -> f32 {
        if self.split.is_some() {
            let pane = self.split_pane_for_row(_sh, row).or(Some(self.split_active));
            if let Some((v, h)) = pane
                && let Some(g) = self.pane_geo(v, h)
            {
                return g.y(_sh, row);
            }
        }
        if let Some(pg) = &self.paper {
            return self.cells.top() + (pg.row_y(row) - self.scroll.y as f64) as f32 * self.z;
        }
        if row < self.fr {
            self.cells.top() + self.ri.start(row) as f32 * self.z
        } else {
            self.cells.top() + self.frozen_h + (self.ri.start(row) as f32 - self.ri.start(self.fr) as f32 - self.scroll.y) * self.z
        }
    }
    /// Screen x of `col`'s right edge. Not `x(col + 1)`: across the freeze line (and between
    /// pages) the next column is laid out elsewhere (#2544).
    pub fn x_end(&self, sh: &Sheet, col: u32) -> f32 {
        self.x(sh, col) + sh.col_width(col) * self.z
    }
    /// Screen y of `row`'s bottom edge (see `x_end`).
    pub fn y_end(&self, sh: &Sheet, row: u32) -> f32 {
        self.y(sh, row) + sh.row_height(row) * self.z
    }
    /// Columns `a` and `b` are on the same side of the freeze line, so they scroll together.
    pub fn same_col_pane(&self, a: u32, b: u32) -> bool {
        (a < self.fc) == (b < self.fc)
    }
    pub fn cell_rect(&self, sh: &Sheet, c: CellRef) -> Rect {
        if self.split.is_some()
            && let Some((v, h)) = self.split_pane_showing(sh, c).or(Some(self.split_active))
            && let Some(g) = self.pane_geo(v, h)
        {
            return g.cell_rect(sh, c);
        }
        Rect::from_min_max(pos2(self.x(sh, c.col), self.y(sh, c.row)), pos2(self.x_end(sh, c.col), self.y_end(sh, c.row)))
    }
    pub fn range_rect(&self, sh: &Sheet, r: RangeRef) -> Rect {
        let a = self.cell_rect(sh, r.start);
        let b = self.cell_rect(sh, r.end);
        Rect::from_min_max(a.min, b.max)
    }
    pub fn col_at(&self, _sh: &Sheet, x: f32) -> u32 {
        if self.split.is_some() {
            let h = if self.split.as_ref().is_some_and(|sp| sp.has_x) && self.split_x().is_some_and(|sx| x >= sx) { 1 } else { 0 };
            if let Some(g) = self.pane_geo(0, h) {
                return g.col_at(_sh, x);
            }
        }
        if let Some(pg) = &self.paper {
            return pg.col_at(self.scroll.x as f64 + ((x - self.cells.left()) / self.z) as f64);
        }
        let dx = (x - self.cells.left()) / self.z;
        if dx < self.frozen_w / self.z {
            self.ci.at(dx.max(0.0) as f64)
        } else {
            self.ci.at(self.ci.start(self.fc) + self.scroll.x as f64 + (dx - self.frozen_w / self.z) as f64)
        }
    }
    pub fn row_at(&self, _sh: &Sheet, y: f32) -> u32 {
        if self.split.is_some() {
            let v = if self.split.as_ref().is_some_and(|sp| sp.has_y) && self.split_y().is_some_and(|sy| y >= sy) { 1 } else { 0 };
            if let Some(g) = self.pane_geo(v, 0) {
                return g.row_at(_sh, y);
            }
        }
        if let Some(pg) = &self.paper {
            return pg.row_at(self.scroll.y as f64 + ((y - self.cells.top()) / self.z) as f64);
        }
        let dy = (y - self.cells.top()) / self.z;
        if dy < self.frozen_h / self.z {
            self.ri.at(dy.max(0.0) as f64)
        } else {
            self.ri.at(self.ri.start(self.fr) + self.scroll.y as f64 + (dy - self.frozen_h / self.z) as f64)
        }
    }
    pub fn cell_at(&self, sh: &Sheet, p: Pos2) -> CellRef {
        if self.split.is_some()
            && let Some((v, h)) = self.pane_at(p)
            && let Some(g) = self.pane_geo(v, h)
        {
            return CellRef::new(g.row_at(sh, p.y), g.col_at(sh, p.x));
        }
        CellRef::new(self.row_at(sh, p.y), self.col_at(sh, p.x))
    }
    /// Screen x of `col` using the pane column whose heading is at screen `x` (for header
    /// hit-testing and resizing over a split pane).
    pub fn col_x(&self, sh: &Sheet, x: f32, col: u32) -> f32 {
        if self.split.is_some() {
            let h = if self.split.as_ref().is_some_and(|sp| sp.has_x) && self.split_x().is_some_and(|sx| x >= sx) { 1 } else { 0 };
            if let Some(g) = self.pane_geo(0, h) {
                return g.x(sh, col);
            }
        }
        self.x(sh, col)
    }
    /// Screen y of `row` using the pane row whose heading is at screen `y`.
    pub fn row_y(&self, sh: &Sheet, y: f32, row: u32) -> f32 {
        if self.split.is_some() {
            let v = if self.split.as_ref().is_some_and(|sp| sp.has_y) && self.split_y().is_some_and(|sy| y >= sy) { 1 } else { 0 };
            if let Some(g) = self.pane_geo(v, 0) {
                return g.y(sh, row);
            }
        }
        self.y(sh, row)
    }
    /// The rows from `r0` to `r1` (inclusive) with a height above zero, in order. A run of
    /// hidden rows costs one O(log n) step, so a filter that hides a million rows doesn't make
    /// every frame walk them.
    pub(super) fn shown_rows(&self, r0: u32, r1: u32) -> impl Iterator<Item = u32> + '_ {
        self.ri.visible(r0, r1)
    }
    /// The columns from `c0` to `c1` (inclusive) with a width above zero (see `shown_rows`).
    pub(super) fn shown_cols(&self, c0: u32, c1: u32) -> impl Iterator<Item = u32> + '_ {
        self.ci.visible(c0, c1)
    }
    /// Visible scrolled rows (from the first visible row after the frozen ones).
    pub(super) fn scroll_rows(&self, _sh: &Sheet) -> (u32, u32) {
        let top = self.ri.start(self.fr) + self.scroll.y as f64;
        let r0 = self.ri.at(top).max(self.fr);
        let r1 = self.ri.at(top + ((self.cells.height() - self.frozen_h) / self.z) as f64).min(MAX_ROWS - 1);
        (r0, r1)
    }
    pub(super) fn scroll_cols(&self, _sh: &Sheet) -> (u32, u32) {
        let left = self.ci.start(self.fc) + self.scroll.x as f64;
        let c0 = self.ci.at(left).max(self.fc);
        let c1 = self.ci.at(left + ((self.cells.width() - self.frozen_w) / self.z) as f64).min(MAX_COLS - 1);
        (c0, c1)
    }
    /// Screen areas of the panes (frozen rows/columns or the scrolling part) that hold part of `r`.
    /// The panes share one coordinate system, so a range that is not clipped to these is also drawn
    /// over the frozen rows/columns when it is scrolled under them.
    pub fn range_panes(&self, r: RangeRef) -> Vec<Rect> {
        if self.split.is_some() {
            let mut out = Vec::new();
            for (v, h, rect) in self.split_panes() {
                let Some(pg) = self.pane_geo(v, h) else { continue };
                let r0 = pg.ri.at(pg.scroll.y as f64).max(0);
                let r1 = pg.ri.at(pg.scroll.y as f64 + (pg.cells.height() / pg.z.max(0.1)) as f64).min(MAX_ROWS - 1);
                let c0 = pg.ci.at(pg.scroll.x as f64).max(0);
                let c1 = pg.ci.at(pg.scroll.x as f64 + (pg.cells.width() / pg.z.max(0.1)) as f64).min(MAX_COLS - 1);
                if r.start.row <= r1 && r.end.row >= r0 && r.start.col <= c1 && r.end.col >= c0 {
                    out.push(rect);
                }
            }
            return out;
        }
        let split = pos2(self.cells.left() + self.frozen_w, self.cells.top() + self.frozen_h);
        let mut xs = Vec::new();
        if r.start.col < self.fc {
            xs.push((self.cells.left(), split.x));
        }
        if r.end.col >= self.fc {
            xs.push((split.x, self.cells.right()));
        }
        let mut ys = Vec::new();
        if r.start.row < self.fr {
            ys.push((self.cells.top(), split.y));
        }
        if r.end.row >= self.fr {
            ys.push((split.y, self.cells.bottom()));
        }
        ys.iter().flat_map(|&(y0, y1)| xs.iter().map(move |&(x0, x1)| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1)))).collect()
    }
    /// True when cell `c` is in the scrolling pane but scrolled entirely under the frozen rows or columns.
    pub fn hidden_under_frozen(&self, sh: &Sheet, c: CellRef) -> bool {
        let r = self.cell_rect(sh, c);
        (self.fc > 0 && c.col >= self.fc && r.right() <= self.cells.left() + self.frozen_w)
            || (self.fr > 0 && c.row >= self.fr && r.bottom() <= self.cells.top() + self.frozen_h)
    }
}
