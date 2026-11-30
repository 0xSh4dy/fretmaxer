//! Dark palette, global egui styling and background painting.

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Shadow, Stroke, TextStyle, Ui,
};

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

pub const BG_TOP: Color32 = Color32::from_rgb(14, 18, 28);
pub const BG_BOTTOM: Color32 = Color32::from_rgb(7, 9, 15);

pub const SURFACE: Color32 = Color32::from_rgb(18, 22, 33);
pub const CARD: Color32 = Color32::from_rgb(22, 27, 41);
pub const CARD_HOVER: Color32 = Color32::from_rgb(29, 35, 52);
pub const CARD_INNER: Color32 = Color32::from_rgb(16, 20, 30);

pub const BORDER: Color32 = Color32::from_rgb(35, 42, 59);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(52, 62, 86);

pub const TEXT: Color32 = Color32::from_rgb(234, 239, 248);
pub const MUTED: Color32 = Color32::from_rgb(148, 159, 184);
pub const FAINT: Color32 = Color32::from_rgb(95, 106, 130);

pub const ACCENT: Color32 = Color32::from_rgb(94, 234, 212);
pub const ON_ACCENT: Color32 = Color32::from_rgb(6, 24, 21);

pub const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
pub const AMBER: Color32 = Color32::from_rgb(251, 191, 36);
pub const VIOLET: Color32 = Color32::from_rgb(167, 139, 250);

// ---------------------------------------------------------------------------
// Color helpers
// ---------------------------------------------------------------------------

/// Same color, with an explicit alpha channel.
pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

/// Linear mix between two opaque colors.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

// ---------------------------------------------------------------------------
// Global styling
// ---------------------------------------------------------------------------

pub fn configure(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);

    let mut visuals = egui::Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = None;
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = SURFACE;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.extreme_bg_color = Color32::from_rgb(9, 12, 19);
    visuals.faint_bg_color = Color32::from_rgb(25, 30, 44);
    visuals.selection.bg_fill = alpha(ACCENT, 55);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.hyperlink_color = ACCENT;
    visuals.window_shadow = Shadow {
        offset: [0, 16],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    visuals.popup_shadow = Shadow {
        offset: [0, 8],
        blur: 20,
        spread: 0,
        color: Color32::from_black_alpha(100),
    };
    visuals.slider_trailing_fill = true;
    visuals.handle_shape = egui::style::HandleShape::Circle;
    visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);

    let w = &mut visuals.widgets;

    w.noninteractive.bg_fill = CARD;
    w.noninteractive.weak_bg_fill = CARD;
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.noninteractive.corner_radius = CornerRadius::same(10);

    w.inactive.bg_fill = Color32::from_rgb(32, 39, 56);
    w.inactive.weak_bg_fill = SURFACE;
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0, MUTED);
    w.inactive.corner_radius = CornerRadius::same(9);

    w.hovered.bg_fill = CARD_HOVER;
    w.hovered.weak_bg_fill = CARD_HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.corner_radius = CornerRadius::same(9);

    w.active.bg_fill = alpha(ACCENT, 34);
    w.active.weak_bg_fill = alpha(ACCENT, 34);
    w.active.bg_stroke = Stroke::new(1.0, ACCENT);
    w.active.fg_stroke = Stroke::new(1.0, ACCENT);
    w.active.corner_radius = CornerRadius::same(9);

    w.open.bg_fill = CARD_HOVER;
    w.open.weak_bg_fill = CARD_HOVER;
    w.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = CornerRadius::same(9);

    ctx.all_styles_mut(move |style| {
        style.visuals = visuals.clone();
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.window_margin = Margin::same(12);
        style.spacing.interact_size.y = 26.0;
        style.animation_time = 0.16;
        style.text_styles = [
            (TextStyle::Heading, FontId::proportional(24.0)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(13.0)),
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into_iter()
        .collect();
    });
}

// ---------------------------------------------------------------------------
// Frames
// ---------------------------------------------------------------------------

/// Standard content card.
pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(20))
}

/// Card with a soft drop shadow, for the main hero surfaces.
pub fn raised_card_frame() -> Frame {
    card_frame().shadow(Shadow {
        offset: [0, 12],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(90),
    })
}

// ---------------------------------------------------------------------------
// Background
// ---------------------------------------------------------------------------

pub fn paint_background(ui: &Ui) {
    let rect = ui.max_rect();

    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), BG_TOP);
    mesh.colored_vertex(rect.right_top(), BG_TOP);
    mesh.colored_vertex(rect.left_bottom(), BG_BOTTOM);
    mesh.colored_vertex(rect.right_bottom(), BG_BOTTOM);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    ui.painter().add(mesh);

    soft_glow(
        ui.painter(),
        Pos2::new(rect.right() - 80.0, rect.top() + 20.0),
        440.0,
        alpha(ACCENT, 26),
    );
    soft_glow(
        ui.painter(),
        Pos2::new(rect.left() + 40.0, rect.bottom() - 10.0),
        380.0,
        alpha(VIOLET, 22),
    );
}

/// Cheap radial falloff drawn as concentric translucent circles.
pub fn soft_glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let steps = 30;
    for i in (0..steps).rev() {
        let t = i as f32 / (steps - 1) as f32;
        let r = radius * (0.18 + 0.82 * t);
        let a = (color.a() as f32 * (1.0 - t).powf(2.4)) as u8;
        painter.circle_filled(center, r, alpha(color, a));
    }
}
