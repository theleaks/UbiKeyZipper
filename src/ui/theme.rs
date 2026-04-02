use egui::{Color32, CornerRadius, Stroke, Visuals};

pub fn dark_theme() -> Visuals {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(18, 18, 24);
    visuals.window_fill = Color32::from_rgb(18, 18, 24);
    visuals.extreme_bg_color = Color32::from_rgb(12, 12, 18);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(35, 35, 48);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(180, 180, 200));
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(50, 50, 70);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::from_rgb(220, 220, 240));
    visuals.widgets.active.bg_fill = Color32::from_rgb(70, 130, 230);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.selection.bg_fill = Color32::from_rgb(70, 130, 230);
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals
}

pub const ACCENT: Color32 = Color32::from_rgb(70, 130, 230);
pub const SUCCESS: Color32 = Color32::from_rgb(80, 200, 120);
pub const ERROR: Color32 = Color32::from_rgb(230, 70, 70);
pub const WARNING: Color32 = Color32::from_rgb(230, 180, 50);
pub const SIDEBAR_BG: Color32 = Color32::from_rgb(24, 24, 32);
