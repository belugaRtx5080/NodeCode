use egui::{
    Align2, Color32, CornerRadius, FontId, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub const BG_BAR: Color32 = Color32::from_rgb(0x12, 0x13, 0x17);
pub const BG_PANEL: Color32 = Color32::from_rgb(0x16, 0x18, 0x1D);
pub const BG_VIEWPORT: Color32 = Color32::from_rgb(0x11, 0x12, 0x15);
pub const BG_CONTROL: Color32 = Color32::from_rgb(0x18, 0x1A, 0x20);
pub const BG_CONTROL_HOVER: Color32 = Color32::from_rgb(0x20, 0x23, 0x2C);
pub const BORDER: Color32 = Color32::from_rgb(0x26, 0x2A, 0x34);
pub const HATCH: Color32 = Color32::from_rgb(0x17, 0x19, 0x20);
pub const TEXT_ACTIVE: Color32 = Color32::from_rgb(0xD6, 0xDA, 0xE6);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xB2);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x66, 0x6C, 0x7C);

pub fn apply_low_profile_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.window_fill = BG_PANEL;
    style.visuals.panel_fill = BG_PANEL;
    style.visuals.extreme_bg_color = Color32::from_rgb(0x11, 0x12, 0x15);
    style.visuals.faint_bg_color = BG_CONTROL;
    style.visuals.window_stroke = Stroke::new(1.0_f32, BORDER);

    let sharp = CornerRadius::same(1);
    style.visuals.window_corner_radius = sharp;
    style.visuals.menu_corner_radius = sharp;
    style.visuals.widgets.noninteractive.corner_radius = sharp;
    style.visuals.widgets.inactive.corner_radius = sharp;
    style.visuals.widgets.hovered.corner_radius = sharp;
    style.visuals.widgets.active.corner_radius = sharp;
    style.visuals.widgets.open.corner_radius = sharp;

    style.visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_ACTIVE);

    style.visuals.widgets.inactive.bg_fill = BG_CONTROL;
    style.visuals.widgets.inactive.weak_bg_fill = BG_CONTROL;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_MUTED);

    style.visuals.widgets.hovered.bg_fill = BG_CONTROL_HOVER;
    style.visuals.widgets.hovered.weak_bg_fill = BG_CONTROL_HOVER;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x34, 0x38, 0x46));
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_ACTIVE);

    style.visuals.widgets.active.bg_fill = BG_CONTROL_HOVER;
    style.visuals.widgets.active.weak_bg_fill = BG_CONTROL_HOVER;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_ACTIVE);

    style.visuals.widgets.open.bg_fill = BG_CONTROL_HOVER;
    style.visuals.widgets.open.weak_bg_fill = BG_CONTROL_HOVER;
    style.visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT_ACTIVE);

    style.visuals.selection.bg_fill = Color32::from_rgb(0x26, 0x2A, 0x36);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, TEXT_ACTIVE);
    style.visuals.window_shadow = egui::Shadow::NONE;
    style.visuals.popup_shadow = egui::Shadow::NONE;
    ctx.set_style(style);
}

pub fn subtle_button(ui: &mut Ui, text: &str, active: bool) -> Response {
    let font = FontId::monospace(11.0);
    let probe = ui.painter().layout_no_wrap(text.to_string(), font.clone(), TEXT_MUTED);
    let size = Vec2::new(probe.size().x + 18.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let fill = if active || hovered { BG_CONTROL_HOVER } else { BG_CONTROL };
        let stroke = if active || hovered {
            Stroke::new(1.0_f32, Color32::from_rgb(0x34, 0x38, 0x46))
        } else {
            Stroke::new(1.0_f32, BORDER)
        };
        let color = if active || hovered { TEXT_ACTIVE } else { TEXT_MUTED };
        let painter = ui.painter();
        painter.rect_filled(rect, 1.0, fill);
        painter.rect_stroke(rect, 1.0, stroke, StrokeKind::Inside);
        painter.text(rect.center(), Align2::CENTER_CENTER, text, font, color);
    }
    response
}
