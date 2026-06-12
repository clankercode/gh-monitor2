use eframe::egui;

pub const BG_DARK: egui::Color32 = egui::Color32::from_rgba_premultiplied(11, 15, 19, 225);
pub const BG_TRANSPARENT: egui::Color32 = egui::Color32::TRANSPARENT;
pub const BG_GROUP: egui::Color32 = egui::Color32::from_rgba_premultiplied(18, 24, 32, 235);
pub const BG_HOVER: egui::Color32 = egui::Color32::from_rgba_premultiplied(28, 36, 48, 240);
pub const BORDER_HIGHLIGHT: egui::Color32 =
    egui::Color32::from_rgba_premultiplied(60, 80, 100, 180);

pub const ACCENT_GREEN: egui::Color32 = egui::Color32::from_rgb(57, 255, 143);
pub const ACCENT_CYAN: egui::Color32 = egui::Color32::from_rgb(0, 212, 255);
pub const WARNING: egui::Color32 = egui::Color32::from_rgb(255, 180, 0);
pub const ERROR: egui::Color32 = egui::Color32::from_rgb(255, 70, 70);

pub const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(220, 230, 240);
pub const TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(120, 135, 150);

const REPO_PALETTE: [egui::Color32; 10] = [
    egui::Color32::from_rgb(57, 255, 143),
    egui::Color32::from_rgb(0, 212, 255),
    egui::Color32::from_rgb(255, 110, 199),
    egui::Color32::from_rgb(255, 200, 0),
    egui::Color32::from_rgb(165, 120, 255),
    egui::Color32::from_rgb(255, 140, 50),
    egui::Color32::from_rgb(100, 220, 200),
    egui::Color32::from_rgb(255, 90, 90),
    egui::Color32::from_rgb(130, 230, 100),
    egui::Color32::from_rgb(200, 180, 255),
];

pub fn repo_color(repo: &str) -> egui::Color32 {
    let mut hash: u32 = 5381;
    for byte in repo.bytes() {
        hash = hash.wrapping_mul(33).wrapping_add(byte as u32);
    }
    REPO_PALETTE[(hash as usize) % REPO_PALETTE.len()]
}

pub fn apply_theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(font_id) = fonts
        .font_data
        .keys()
        .find(|k| k.contains("mono") || k.contains("Mono"))
    {
        let data = fonts.font_data[font_id].clone();
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, font_id.clone());
        fonts.font_data.insert("preferred_mono".to_owned(), data);
    }
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_TRANSPARENT;
    visuals.window_fill = BG_DARK;
    visuals.faint_bg_color = egui::Color32::from_rgba_premultiplied(16, 20, 25, 200);
    visuals.widgets.noninteractive.corner_radius = 4.into();
    visuals.widgets.inactive.corner_radius = 4.into();
    visuals.widgets.hovered.corner_radius = 4.into();
    visuals.widgets.active.corner_radius = 4.into();
    visuals.widgets.noninteractive.bg_fill = BG_GROUP;
    visuals.widgets.inactive.bg_fill = BG_GROUP;
    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.active.bg_fill = BG_HOVER;
    ctx.set_visuals(visuals);

    let mut style: egui::Style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = egui::vec2(4.0, 4.0);
    style.drag_value_text_style = egui::TextStyle::Monospace;
    ctx.set_global_style(style);
}
