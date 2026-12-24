//! In-app help for the Draw tab's ink tools, with no internet needed.

/// Short help about what the Draw tab does today.
pub(super) fn ink_help(ui: &mut egui::Ui) {
    let lang = crate::i18n::current(ui.ctx());
    for (heading, text) in [
        (
            "Pens",
            "Drag on the sheet with a pen to draw ink. Pen and Pen Black draw black, Pen Blue draws blue, and Pen Red draws red. Highlighter draws a wide yellow line. Brush Pen draws a thick dark blue line, Fountain Pen a black line, and Pencil a thin grey line.",
        ),
        ("Eraser", "Click or drag the Eraser over ink to remove the whole stroke it touches."),
        ("Ink to Shape", "Turns the last ink stroke into a line, rectangle, triangle or ellipse."),
        (
            "Undo and Repeat",
            "Can't Undo undoes the last change. Can't Repeat does again the last change you undid, and is grey when there is nothing to redo.",
        ),
        ("Ink Replay", "Plays back the ink strokes on the active sheet one after another."),
    ] {
        ui.label(egui::RichText::new(lang.tr(heading)).strong());
        ui.add(egui::Label::new(lang.tr(text)).wrap());
        ui.add_space(4.0);
    }
}
