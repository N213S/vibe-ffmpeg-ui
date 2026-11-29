use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Margin, RichText,
    Stroke,
};
use std::sync::Arc;

pub const ACCENT_BLUE: Color32 = Color32::from_rgb(59, 130, 246);
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(34, 197, 94);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);

/// Theme-aware color palette for Dark and Light modes.
#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub bg_main: Color32,
    pub bg_panel: Color32,
    pub bg_card: Color32,
    pub border_subtle: Color32,
    pub text_muted: Color32,
    pub button_fill: Color32,
    pub button_hover: Color32,
    pub button_disabled_fill: Color32,
    pub extreme_bg: Color32,
    pub accent_blue: Color32,
    pub accent_green: Color32,
    pub accent_amber: Color32,
    pub accent_red: Color32,
}

const DARK_PALETTE: ThemePalette = ThemePalette {
    bg_main: Color32::from_rgb(15, 18, 25),
    bg_panel: Color32::from_rgb(22, 26, 36),
    bg_card: Color32::from_rgb(28, 33, 46),
    border_subtle: Color32::from_rgb(48, 56, 76),
    text_muted: Color32::from_rgb(148, 163, 184),
    button_fill: Color32::from_rgb(35, 42, 58),
    button_hover: Color32::from_rgb(47, 57, 79),
    button_disabled_fill: Color32::from_gray(55),
    extreme_bg: Color32::from_rgb(11, 13, 19),
    accent_blue: ACCENT_BLUE,
    accent_green: ACCENT_GREEN,
    accent_amber: ACCENT_AMBER,
    accent_red: ACCENT_RED,
};

const LIGHT_PALETTE: ThemePalette = ThemePalette {
    bg_main: Color32::from_rgb(241, 245, 249),
    bg_panel: Color32::from_rgb(248, 250, 252),
    bg_card: Color32::from_rgb(255, 255, 255),
    border_subtle: Color32::from_rgb(203, 213, 225),
    text_muted: Color32::from_rgb(71, 85, 105),
    button_fill: Color32::from_rgb(226, 232, 240),
    button_hover: Color32::from_rgb(203, 213, 225),
    button_disabled_fill: Color32::from_rgb(226, 232, 240),
    extreme_bg: Color32::from_rgb(255, 255, 255),
    accent_blue: Color32::from_rgb(37, 99, 235),
    accent_green: Color32::from_rgb(21, 128, 61),
    accent_amber: Color32::from_rgb(180, 83, 9),
    accent_red: Color32::from_rgb(220, 38, 38),
};

/// Returns the active color palette matching the UI's current Dark/Light mode.
pub fn palette(ui: &egui::Ui) -> ThemePalette {
    if ui.visuals().dark_mode {
        DARK_PALETTE
    } else {
        LIGHT_PALETTE
    }
}

fn build_visuals(dark_mode: bool) -> egui::Visuals {
    let p = if dark_mode { DARK_PALETTE } else { LIGHT_PALETTE };
    let mut visuals = if dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.window_fill = p.bg_panel;
    visuals.panel_fill = p.bg_main;
    visuals.faint_bg_color = p.bg_card;
    visuals.extreme_bg_color = p.extreme_bg;
    visuals.selection.bg_fill = p.accent_blue;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border_subtle);
    visuals.widgets.inactive.bg_fill = p.button_fill;
    visuals.widgets.hovered.bg_fill = p.button_hover;
    visuals.widgets.active.bg_fill = p.accent_blue;
    if !dark_mode {
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(15, 23, 42));
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(30, 41, 59));
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::from_rgb(15, 23, 42));
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::from_rgb(15, 23, 42));
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border_subtle);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(148, 163, 184));
    }
    visuals
}

/// Applies Dark/Light studio styling and loads Windows Thai/Unicode fallback fonts.
pub fn configure_style_and_fonts(ctx: &egui::Context) {
    ctx.set_visuals_of(egui::Theme::Dark, build_visuals(true));
    ctx.set_visuals_of(egui::Theme::Light, build_visuals(false));

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
    });

    load_unicode_fonts(ctx);
}

fn load_unicode_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Prepend primary UI fonts so Latin, Vietnamese diacritics, Cyrillic, and Thai use crisp native metrics.
    let primary_fonts = [
        ("tahoma", &["C:\\Windows\\Fonts\\tahoma.ttf"][..]),
        ("leelawadee", &["C:\\Windows\\Fonts\\leelawui.ttf"][..]),
        ("segoe_ui", &["C:\\Windows\\Fonts\\segoeui.ttf"][..]),
    ];

    for (name, candidates) in primary_fonts {
        if let Some(bytes) = read_first_available_font(candidates) {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
            if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
                prop.insert(0, name.to_string());
            }
            if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
                mono.push(name.to_string());
            }
        }
    }

    // Append CJK, Korean Hangul, and broad Latin/Cyrillic fallbacks without overriding primary Latin metrics.
    let fallback_fonts = [
        (
            "cjk_kr",
            &[
                "C:\\Windows\\Fonts\\malgun.ttf",
                "C:\\Windows\\Fonts\\gulim.ttc",
            ][..],
        ),
        (
            "cjk_jp",
            &[
                "C:\\Windows\\Fonts\\meiryo.ttc",
                "C:\\Windows\\Fonts\\YuGothR.ttc",
                "C:\\Windows\\Fonts\\msgothic.ttc",
            ][..],
        ),
        (
            "cjk_sc",
            &[
                "C:\\Windows\\Fonts\\msyh.ttc",
                "C:\\Windows\\Fonts\\simsun.ttc",
            ][..],
        ),
        (
            "cjk_tc",
            &[
                "C:\\Windows\\Fonts\\msjh.ttc",
                "C:\\Windows\\Fonts\\mingliub.ttc",
            ][..],
        ),
        ("arial_fallback", &["C:\\Windows\\Fonts\\arial.ttf"][..]),
    ];

    for (name, candidates) in fallback_fonts {
        if let Some(bytes) = read_first_available_font(candidates) {
            fonts
                .font_data
                .insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
            if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
                prop.push(name.to_string());
            }
            if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
                mono.push(name.to_string());
            }
        }
    }

    ctx.set_fonts(fonts);
}

fn read_first_available_font(paths: &[&str]) -> Option<Vec<u8>> {
    for path in paths {
        if let Ok(bytes) = std::fs::read(path)
            && !bytes.is_empty()
        {
            return Some(bytes);
        }
    }
    None
}

/// Standard rounded card frame used across queue and settings sections.
pub fn card_frame(ui: &egui::Ui) -> Frame {
    let p = palette(ui);
    Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0, p.border_subtle))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
}

/// Computes a uniform width across a group of button labels so sibling buttons match in size.
pub fn uniform_button_width(ui: &egui::Ui, labels: &[&str], min_width: f32) -> f32 {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let pad_x = ui.spacing().button_padding.x * 2.0 + 4.0;
    let max_text_w = labels
        .iter()
        .map(|text| {
            ui.fonts_mut(|f| {
                f.layout_no_wrap((*text).to_string(), font_id.clone(), Color32::WHITE)
                    .size()
                    .x
            })
        })
        .fold(0.0_f32, f32::max);
    (max_text_w + pad_x).max(min_width)
}

/// Standard height for regular toolbar/card action buttons using current button padding.
pub fn standard_button_height(ui: &egui::Ui) -> f32 {
    let text_h = ui.text_style_height(&egui::TextStyle::Button);
    (text_h + ui.spacing().button_padding.y * 2.0).max(ui.spacing().interact_size.y)
}

/// Renders a button with an explicit uniform size and optional custom fill color.
pub fn uniform_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    height: f32,
    fill: Option<Color32>,
) -> egui::Response {
    let p = palette(ui);
    let is_accent = fill.is_some_and(|bg| {
        bg == ACCENT_BLUE || bg == p.accent_blue || bg == ACCENT_RED || bg == p.accent_red
    });
    let text = if is_accent {
        RichText::new(label).color(Color32::WHITE)
    } else {
        RichText::new(label)
    };
    let mut btn = egui::Button::new(text).min_size(egui::vec2(width, height));
    if let Some(bg) = fill {
        btn = btn.fill(bg);
    }
    ui.add(btn)
}

/// Maps dark-mode accent constants to theme-appropriate foreground/stroke colors.
pub fn adaptive_accent(ui: &egui::Ui, color: Color32) -> Color32 {
    let p = palette(ui);
    if color == ACCENT_BLUE {
        p.accent_blue
    } else if color == ACCENT_GREEN {
        p.accent_green
    } else if color == ACCENT_AMBER {
        p.accent_amber
    } else if color == ACCENT_RED {
        p.accent_red
    } else {
        color
    }
}

/// Renders a compact colored status badge pill.
pub fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let c = adaptive_accent(ui, color);
    let alpha = if ui.visuals().dark_mode { 32 } else { 24 };
    let bg = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha);
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, c))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).strong().color(c));
        });
}
