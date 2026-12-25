use super::controls::{act, anchor_keytip, checkbox_on, control_keytip, invoke, keytip, menu_items, sep};
use super::{Color32, Icon, Sense, SheetApp, Tokens, Ui, big_button, json, keytip_table, vec2};

pub(super) fn page_layout(app: &mut SheetApp, ui: &mut Ui) {
    let th = big_button(ui, Icon::Theme, "Themes", "Themes", true);
    anchor_keytip(app, ui, &th, &["pageLayout.theme"]);
    egui::Popup::menu(&th).show(|ui| {
        for (name, colors) in gridcraft_engine::cmd::view::themes() {
            ui.horizontal(|ui| {
                for c in colors.iter().skip(4).take(6) {
                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                    ui.painter().rect_filled(r, 1.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8));
                }
                if ui.button(name).clicked() {
                    act(app, "pageLayout.theme", json!({"name": name}));
                }
            });
        }
    });
    sep(ui);
    let m = big_button(ui, Icon::Margins, "Margins", "Margins", true);
    for sequence in keytip_table::group_extension(app.keytips.prefix().unwrap_or_default(), &["pageLayout.margins", "dialog:pageSetup"]) {
        keytip(app, ui, sequence, m.rect.center_bottom());
    }
    egui::Popup::menu(&m).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Normal", "pageLayout.margins", json!({"preset": "normal"})),
                ("Wide", "pageLayout.margins", json!({"preset": "wide"})),
                ("Narrow", "pageLayout.margins", json!({"preset": "narrow"})),
                ("Custom Margins…", "dialog:pageSetup", json!({})),
            ],
        );
    });
    let o = big_button(ui, Icon::Orient, "Page Layout|Orientation", "Page Layout|Orientation", true);
    control_keytip(app, ui, &o, "pageLayout.orientation");
    egui::Popup::menu(&o).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Portrait", "pageLayout.orientation", json!({"orientation": "portrait"})),
                ("Landscape", "pageLayout.orientation", json!({"orientation": "landscape"})),
            ],
        );
    });
    let s = big_button(ui, Icon::Paper, "Size", "Paper Size", true);
    control_keytip(app, ui, &s, "pageLayout.size");
    egui::Popup::menu(&s).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).max_height_from_constrain(true).show(|ui| {
        let lang = app.ui.language;
        egui::ScrollArea::vertical().vertical_scroll_bar_label(lang.tr("Paper Size")).show(ui, |ui| {
            for (paper, _, _) in gridcraft_engine::model::paper::PAPERS {
                let row = ui.button(lang.tr(paper));
                if row.gained_focus() && !ui.clip_rect().contains_rect(row.rect) {
                    row.scroll_to_me(None);
                }
                if row.clicked() {
                    ui.close();
                    act(app, "pageLayout.size", json!({"paper": paper}));
                }
            }
        });
    });
    let pa = big_button(ui, Icon::PrintArea, "Print\nArea", "Print Area", true);
    anchor_keytip(app, ui, &pa, &["pageLayout.printArea"]);
    egui::Popup::menu(&pa).show(|ui| {
        menu_items(
            app,
            ui,
            &[("Set Print Area", "pageLayout.printArea", json!({})), ("Clear Print Area", "pageLayout.printArea", json!({"clear": true}))],
        );
    });
    let br = big_button(ui, Icon::PageBreak, "Breaks", "Page Breaks", true);
    for sequence in keytip_table::group_extension(app.keytips.prefix().unwrap_or_default(), &["pageLayout.breaks"]) {
        keytip(app, ui, sequence, br.rect.center_bottom());
    }
    egui::Popup::menu(&br).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Insert Page Break", "pageLayout.breaks", json!({"insert": true})),
                ("Remove Page Break", "pageLayout.breaks", json!({"remove": true})),
                ("Reset All Page Breaks", "pageLayout.breaks", json!({"reset": true})),
            ],
        );
    });
    let __k = big_button(ui, Icon::Sheet, "Print\nTitles", "Print Titles", false);
    control_keytip(app, ui, &__k, "pageLayout.printTitles");
    if __k.clicked() {
        app.open_dialog("pageSetup", json!({"tab": "Sheet"}));
    }
    sep(ui);
    let sh = app
        .session
        .active()
        .and_then(|d| d.wb.active().map(|s| (s.show_gridlines, s.show_headings, s.print.gridlines, s.print.headings)))
        .unwrap_or((true, true, false, false));
    // These two checkboxes mean the screen view vs. the printed page. English shows "View" (as in
    // Excel), but the key is distinct from the "View" tab so languages can word them apart.
    let screen = app.ui.language.tr("Sheet Options|View");
    let print = app.ui.language.tr("Print");
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(app.ui.language.tr("Gridlines")).strong().small());
        let mut v = sh.0;
        let resp = ui.checkbox(&mut v, screen);
        control_keytip(app, ui, &resp, "view.gridlines");
        if resp.changed() || invoke(app, "view.gridlines") {
            act(app, "view.gridlines", json!({"on": checkbox_on(resp.changed(), v)}));
        }
        let mut p = sh.2;
        let resp = ui.checkbox(&mut p, print);
        control_keytip(app, ui, &resp, "pageLayout.printGridlines");
        if resp.changed() || invoke(app, "pageLayout.printGridlines") {
            act(app, "pageLayout.printGridlines", json!({"on": checkbox_on(resp.changed(), p)}));
        }
    });
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(app.ui.language.tr("Headings")).strong().small());
        let mut v = sh.1;
        let resp = ui.checkbox(&mut v, screen);
        control_keytip(app, ui, &resp, "view.headings");
        if resp.changed() || invoke(app, "view.headings") {
            act(app, "view.headings", json!({"on": checkbox_on(resp.changed(), v)}));
        }
        let mut p = sh.3;
        let resp = ui.checkbox(&mut p, print);
        control_keytip(app, ui, &resp, "pageLayout.printHeadings");
        if resp.changed() || invoke(app, "pageLayout.printHeadings") {
            act(app, "pageLayout.printHeadings", json!({"on": checkbox_on(resp.changed(), p)}));
        }
    });
    let rtl = app.session.active().and_then(|d| d.wb.active()).is_some_and(|s| s.right_to_left);
    let r = big_button(ui, Icon::SheetRtl, "Sheet\nRight-to-Left", "Sheet Right-to-Left", false);
    if rtl {
        let t = Tokens::get(ui.ctx());
        ui.painter().rect_stroke(r.rect, 5.0, egui::Stroke::new(1.0, t.separator), egui::StrokeKind::Inside);
    }
    if r.clicked() {
        act(app, "view.rightToLeft", json!({"on": !rtl}));
    }
    sep(ui);
    theme_colors_menu(app, ui);
    theme_fonts_menu(app, ui);
    let button = big_button(ui, Icon::Settings, "Page Setup", "Page Setup", false);
    if button.clicked() {
        app.open_dialog("pageSetup", json!({}));
    }
    let has_background = app.session.active().and_then(|d| d.wb.active()).is_some_and(|s| s.background.is_some());
    let background_tip = if has_background { "Remove the sheet background" } else { "Sheet background picture" };
    let background = big_button(ui, Icon::Picture, "Background...", background_tip, false);
    control_keytip(app, ui, &background, "pageLayout.background");
    if background.clicked() {
        if has_background {
            act(app, "pageLayout.background", json!({"clear": true}));
        } else {
            act(app, "pageLayout.background", json!({}));
        }
    }
    let fit = app.session.active().and_then(|d| d.wb.active()).map(|s| (s.print.fit_to, s.print.scale)).unwrap_or((None, 100));
    let (pages_wide, pages_tall) = fit.0.unwrap_or((0, 0));
    for (label, wide) in [("Width", true), ("Height", false)] {
        let button = big_button(ui, Icon::PageLayout, label, label, true);
        egui::Popup::menu(&button).show(|ui| {
            for n in 0..=9_u16 {
                let name = match n {
                    0 => app.ui.language.tr("Automatic").to_string(),
                    1 => app.ui.language.tr("1 page").to_string(),
                    _ => app.ui.language.tr_fill("{n} pages", &[("n", &n.to_string())]),
                };
                if ui.radio(n == if wide { pages_wide } else { pages_tall }, name).clicked() {
                    ui.close();
                    let (w, h) = if wide { (n, pages_tall) } else { (pages_wide, n) };
                    // Both automatic: the sheet prints at its scale again.
                    let params = if w == 0 && h == 0 { json!({"scale": fit.1}) } else { json!({"width": w, "height": h}) };
                    act(app, "pageLayout.scaleToFit", params);
                }
            }
        });
    }
    let button = big_button(ui, Icon::PageLayout, "Scale", "Scale", true);
    egui::Popup::menu(&button).show(|ui| {
        for n in [50_u16, 75, 90, 100, 125, 150, 200] {
            if ui.radio(fit.0.is_none() && fit.1 == n, format!("{n}%")).clicked() {
                ui.close();
                act(app, "pageLayout.scaleToFit", json!({"scale": n}));
            }
        }
    });
    sep(ui);
    super::contextual::arrange_group(app, ui);
    super::missing::page_layout(app, ui);
}

/// Colors: the colours of one theme, keeping the workbook's fonts.
fn theme_colors_menu(app: &mut SheetApp, ui: &mut Ui) {
    let button = big_button(ui, Icon::Theme, "Colors", "Colors", true);
    egui::Popup::menu(&button).show(|ui| {
        for (name, colors) in gridcraft_engine::cmd::view::themes() {
            ui.horizontal(|ui| {
                for c in colors.iter().skip(4).take(6) {
                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                    ui.painter().rect_filled(r, 1.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8));
                }
                if ui.button(name).clicked() {
                    ui.close();
                    let colors: Vec<String> = colors.iter().map(|c| format!("#{c:06X}")).collect();
                    act(app, "pageLayout.themeColors", json!({"colors": colors}));
                }
            });
        }
    });
}

/// Fonts: the heading and body font of the theme.
fn theme_fonts_menu(app: &mut SheetApp, ui: &mut Ui) {
    let now = app.session.active().map(|d| (d.wb.theme.major_font.clone(), d.wb.theme.minor_font.clone())).unwrap_or_default();
    let button = big_button(ui, Icon::FontColor, "Fonts", "Fonts", true);
    egui::Popup::menu(&button).show(|ui| {
        for (major, minor) in [
            ("Aptos Display", "Aptos Narrow"),
            ("Calibri Light", "Calibri"),
            ("Arial", "Arial"),
            ("Cambria", "Calibri"),
            ("Georgia", "Georgia"),
            ("Times New Roman", "Times New Roman"),
            ("Verdana", "Verdana"),
        ] {
            let name = if major == minor { major.to_string() } else { format!("{major} / {minor}") };
            if ui.radio(now.0 == major && now.1 == minor, name).clicked() {
                ui.close();
                act(app, "pageLayout.themeFonts", json!({"major": major, "minor": minor}));
            }
        }
    });
}
