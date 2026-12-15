use crate::model::LatencyQuality;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

// Surface hierarchy (perceptually balanced dark slate, zero purple-blue glow slop)
pub const BG_BASE: Color32 = Color32::from_rgb(11, 15, 23);
pub const BG_SURFACE: Color32 = Color32::from_rgb(17, 23, 34);
pub const BG_ROW: Color32 = Color32::from_rgb(21, 29, 43);
pub const BG_ROW_HOVER: Color32 = Color32::from_rgb(27, 38, 56);
pub const BG_ROW_BEST: Color32 = Color32::from_rgb(16, 38, 44);
pub const BG_PILL: Color32 = Color32::from_rgb(24, 33, 49);

// Borders
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(34, 45, 64);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(51, 65, 85);

// Inks (WCAG AA+ contrast on BG_BASE / BG_SURFACE / BG_ROW)
pub const INK_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
pub const INK_SECONDARY: Color32 = Color32::from_rgb(156, 172, 194);
pub const INK_DIM: Color32 = Color32::from_rgb(130, 146, 170);

// Primary accent (tactile cyan-teal)
pub const ACCENT: Color32 = Color32::from_rgb(45, 212, 191);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(20, 62, 66);
pub const ACCENT_INK: Color32 = Color32::from_rgb(4, 47, 46);

// Semantic status colors (always paired with text/icon labels)
pub const GOOD: Color32 = Color32::from_rgb(52, 211, 153);
pub const FAIR: Color32 = Color32::from_rgb(251, 191, 36);
pub const POOR: Color32 = Color32::from_rgb(248, 113, 113);
pub const DANGER_BG: Color32 = Color32::from_rgb(153, 27, 27);

// Spacing scale (4px baseline grid)
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 20.0;

// Corner radii
pub const RADIUS_SM: f32 = 6.0;
pub const RADIUS_MD: f32 = 10.0;
pub const RADIUS_LG: f32 = 14.0;

#[must_use]
pub const fn quality_color(quality: LatencyQuality) -> Color32 {
    match quality {
        LatencyQuality::Excellent | LatencyQuality::Good => GOOD,
        LatencyQuality::Fair => FAIR,
        LatencyQuality::Poor => POOR,
    }
}

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_BASE;
    visuals.window_fill = BG_SURFACE;
    visuals.extreme_bg_color = BG_BASE;
    visuals.faint_bg_color = BG_SURFACE;

    visuals.selection.bg_fill = ACCENT_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = BG_PILL;
    visuals.widgets.inactive.weak_bg_fill = BG_PILL;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, INK_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = BG_ROW_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BG_ROW_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, INK_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = ACCENT_SOFT;
    visuals.widgets.active.weak_bg_fill = ACCENT_SOFT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, INK_PRIMARY);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(SPACE_SM, SPACE_SM);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.interaction.tooltip_delay = 0.25;
    });
}
