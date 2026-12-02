//! Small custom-painted widgets that give the app its visual identity.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Layout,
    Margin, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::config::CurrentMode;
use crate::theme::*;

// ---------------------------------------------------------------------------
// Brand
// ---------------------------------------------------------------------------

pub fn brand(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        logo(ui);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new("FRETMAXER").size(16.0).color(TEXT));
            ui.label(RichText::new("PITCH · STUDIO").size(9.5).color(FAINT));
        });
    });
}

fn logo(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
    let p = ui.painter();

    p.rect_filled(rect.expand(4.0), CornerRadius::same(15), alpha(ACCENT, 8));
    p.rect(
        rect,
        CornerRadius::same(11),
        alpha(ACCENT, 16),
        Stroke::new(1.0, alpha(ACCENT, 70)),
        StrokeKind::Inside,
    );
    paint_wave(p, rect.shrink2(Vec2::new(9.0, 0.0)), ACCENT, 1.8, 1.6);
}

/// A sine-wave path, used by the logo and the mode tabs.
fn paint_wave(painter: &egui::Painter, rect: Rect, color: Color32, stroke_width: f32, cycles: f32) {
    let points: Vec<Pos2> = (0..=28)
        .map(|i| {
            let t = i as f32 / 28.0;
            Pos2::new(
                rect.left() + t * rect.width(),
                rect.center().y - (t * std::f32::consts::TAU * cycles).sin() * rect.height() * 0.24,
            )
        })
        .collect();
    painter.add(Shape::line(points, Stroke::new(stroke_width, color)));
}

// ---------------------------------------------------------------------------
// Mode switch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum TabIcon {
    Gauge,
    Wave,
}

pub fn mode_switch(ui: &mut Ui, mode: &mut CurrentMode) {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if mode_tab(ui, *mode == CurrentMode::Tuner, "Tuner", TabIcon::Gauge).clicked() {
                    *mode = CurrentMode::Tuner;
                }
                if mode_tab(
                    ui,
                    *mode == CurrentMode::BendVibratoCurve,
                    "Bends & Vibrato",
                    TabIcon::Wave,
                )
                .clicked()
                {
                    *mode = CurrentMode::BendVibratoCurve;
                }
            });
        });
}

fn mode_tab(ui: &mut Ui, selected: bool, label: &str, icon: TabIcon) -> Response {
    let font = FontId::proportional(12.5);
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let size = Vec2::new(text_width + 42.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();

    let fill = if selected {
        alpha(ACCENT, 16)
    } else if hovered {
        alpha(TEXT, 7)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if selected {
        Stroke::new(1.0, alpha(ACCENT, 70))
    } else {
        Stroke::NONE
    };
    let color = if selected {
        ACCENT
    } else if hovered {
        TEXT
    } else {
        MUTED
    };

    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(9),
        fill,
        stroke,
        StrokeKind::Inside,
    );

    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 15.0, rect.center().y),
        Vec2::splat(17.0),
    );
    match icon {
        TabIcon::Gauge => paint_gauge_icon(p, icon_rect, color),
        TabIcon::Wave => paint_wave(p, icon_rect.shrink2(Vec2::new(1.0, 3.0)), color, 1.5, 1.0),
    }
    p.text(
        Pos2::new(rect.left() + 27.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        color,
    );

    response
}

fn paint_gauge_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let center = Pos2::new(rect.center().x, rect.bottom() - 2.0);
    let radius = 6.2;
    let points: Vec<Pos2> = (0..=18)
        .map(|i| {
            let angle = std::f32::consts::PI + (i as f32 / 18.0) * std::f32::consts::PI;
            Pos2::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        })
        .collect();
    painter.add(Shape::line(points, Stroke::new(1.4, color)));
    painter.line_segment(
        [center, Pos2::new(center.x - 2.8, center.y - 5.4)],
        Stroke::new(1.4, color),
    );
    painter.circle_filled(center, 1.3, color);
}

// ---------------------------------------------------------------------------
// Chips and labels
// ---------------------------------------------------------------------------

/// Small status pill with a colored dot and uppercase label.
pub fn status_chip(ui: &mut Ui, color: Color32, label: &str) -> Response {
    let font = FontId::proportional(9.5);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let width = 28.0 + galley.size().x;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 19.0), Sense::hover());
    let p = ui.painter();

    p.rect(
        rect,
        CornerRadius::same(255),
        alpha(color, 14),
        Stroke::new(1.0, alpha(color, 55)),
        StrokeKind::Inside,
    );
    p.circle_filled(Pos2::new(rect.left() + 11.0, rect.center().y), 3.0, color);
    p.galley(
        Pos2::new(rect.left() + 19.0, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );

    response
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 12.0), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::same(2), ACCENT);
        ui.label(RichText::new(text).size(10.5).color(MUTED));
    });
}

pub fn divider(ui: &mut Ui) {
    ui.add_space(3.0);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, BORDER);
    ui.add_space(3.0);
}

/// Label on the left, monospaced value on the right.
pub fn kv_row(ui: &mut Ui, key: &str, value: &str, value_color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(10.5).color(FAINT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .size(10.5)
                    .color(value_color)
                    .family(FontFamily::Monospace),
            );
        });
    });
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

/// Accent-filled call to action. `running` adds a play/pause glyph.
pub fn primary_button(ui: &mut Ui, label: &str, running: Option<bool>, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let fill = if pressed {
        mix(ACCENT, Color32::BLACK, 0.12)
    } else if hovered {
        mix(ACCENT, Color32::WHITE, 0.10)
    } else {
        ACCENT
    };

    let p = ui.painter();
    p.rect_filled(
        rect.translate(Vec2::new(0.0, 2.0)),
        CornerRadius::same(10),
        alpha(ACCENT, 26),
    );
    p.rect(
        rect,
        CornerRadius::same(10),
        fill,
        Stroke::new(1.0, mix(fill, Color32::WHITE, 0.22)),
        StrokeKind::Inside,
    );

    let galley = p.layout_no_wrap(label.to_owned(), FontId::proportional(13.0), ON_ACCENT);
    let icon_space = if running.is_some() { 17.0 } else { 0.0 };
    let total = icon_space + galley.size().x;
    let mut x = rect.center().x - total * 0.5;

    if let Some(running) = running {
        let icon_rect =
            Rect::from_center_size(Pos2::new(x + 5.0, rect.center().y), Vec2::new(10.0, 12.0));
        paint_transport_icon(p, icon_rect, running, ON_ACCENT);
        x += icon_space;
    }

    p.galley(
        Pos2::new(x, rect.center().y - galley.size().y * 0.5),
        galley,
        ON_ACCENT,
    );
    response
}

/// Quiet outlined button.
pub fn ghost_button(ui: &mut Ui, label: &str, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();

    let fill = if hovered {
        alpha(TEXT, 8)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if hovered {
        Stroke::new(1.0, BORDER_STRONG)
    } else {
        Stroke::new(1.0, BORDER)
    };
    let color = if hovered { TEXT } else { MUTED };

    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(9),
        fill,
        stroke,
        StrokeKind::Inside,
    );
    let galley = p.layout_no_wrap(label.to_owned(), FontId::proportional(12.5), color);
    p.galley(
        Pos2::new(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    response
}

fn paint_transport_icon(painter: &egui::Painter, rect: Rect, running: bool, color: Color32) {
    if running {
        let bar = rect.width() * 0.30;
        let gap = rect.width() * 0.22;
        let height = rect.height();
        let left = rect.center().x - gap * 0.5 - bar;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::new(bar, height)),
            CornerRadius::same(1),
            color,
        );
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.center().x + gap * 0.5, rect.top()),
                Vec2::new(bar, height),
            ),
            CornerRadius::same(1),
            color,
        );
    } else {
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(rect.left() + 1.0, rect.top()),
                Pos2::new(rect.right(), rect.center().y),
                Pos2::new(rect.left() + 1.0, rect.bottom()),
            ],
            color,
            Stroke::NONE,
        ));
    }
}

// ---------------------------------------------------------------------------
// Option cards, toggles, stat tiles
// ---------------------------------------------------------------------------

/// Selectable card used for tuning presets.
pub fn option_card(ui: &mut Ui, width: f32, selected: bool, title: &str, detail: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 56.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();

    let fill = if selected {
        mix(CARD_INNER, ACCENT, 0.08)
    } else if hovered {
        CARD_HOVER
    } else {
        CARD_INNER
    };
    let stroke = if selected {
        Stroke::new(1.0, alpha(ACCENT, 140))
    } else if hovered {
        Stroke::new(1.0, BORDER_STRONG)
    } else {
        Stroke::new(1.0, BORDER)
    };

    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(11),
        fill,
        stroke,
        StrokeKind::Inside,
    );

    p.text(
        Pos2::new(rect.left() + 14.0, rect.center().y - 8.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.0),
        if selected { TEXT } else { MUTED },
    );
    p.text(
        Pos2::new(rect.left() + 14.0, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        detail,
        FontId::monospace(9.5),
        if selected { alpha(ACCENT, 200) } else { FAINT },
    );

    let radio = Pos2::new(rect.right() - 19.0, rect.center().y);
    if selected {
        p.circle_filled(radio, 9.0, alpha(ACCENT, 26));
        p.circle_stroke(radio, 6.5, Stroke::new(1.5, ACCENT));
        p.circle_filled(radio, 3.0, ACCENT);
    } else {
        p.circle_stroke(
            radio,
            6.5,
            Stroke::new(1.0, if hovered { BORDER_STRONG } else { BORDER }),
        );
    }

    response
}

/// Custom toggle row. Clicking anywhere on the row flips the value.
pub fn switch_row(ui: &mut Ui, value: &mut bool, title: &str, description: &str) -> Response {
    let has_description = !description.is_empty();
    let height = if has_description { 42.0 } else { 30.0 };
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        *value = !*value;
    }

    let t = ui.ctx().animate_bool(response.id, *value);
    let hovered = response.hovered();
    let p = ui.painter();

    let title_color = if hovered || *value { TEXT } else { MUTED };
    if has_description {
        p.text(
            Pos2::new(rect.left(), rect.top() + 11.0),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.5),
            title_color,
        );
        p.text(
            Pos2::new(rect.left(), rect.top() + 28.0),
            Align2::LEFT_CENTER,
            description,
            FontId::proportional(10.0),
            FAINT,
        );
    } else {
        p.text(
            Pos2::new(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.5),
            title_color,
        );
    }

    let track = Rect::from_center_size(
        Pos2::new(rect.right() - 20.0, rect.center().y),
        Vec2::new(36.0, 20.0),
    );
    let track_fill = mix(Color32::from_rgb(30, 36, 51), ACCENT, t * 0.9);
    let track_stroke = if t > 0.5 {
        alpha(ACCENT, 110)
    } else if hovered {
        BORDER_STRONG
    } else {
        BORDER
    };
    p.rect(
        track,
        CornerRadius::same(10),
        track_fill,
        Stroke::new(1.0, track_stroke),
        StrokeKind::Inside,
    );
    let knob_x = egui::lerp((track.left() + 10.0)..=(track.right() - 10.0), t);
    p.circle_filled(
        Pos2::new(knob_x, track.center().y),
        6.5,
        mix(MUTED, ON_ACCENT, t),
    );

    response
}

/// Compact metric tile for the curve screen.
pub fn stat_tile(
    ui: &mut Ui,
    width: f32,
    label: &str,
    value: &str,
    unit: &str,
    caption: &str,
    accent: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 96.0), Sense::hover());
    let p = ui.painter();

    p.rect(
        rect,
        CornerRadius::same(14),
        CARD,
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );

    p.circle_filled(
        Pos2::new(rect.left() + 19.0, rect.top() + 19.0),
        2.6,
        accent,
    );
    p.text(
        Pos2::new(rect.left() + 28.0, rect.top() + 13.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(9.0),
        MUTED,
    );

    let value_galley = p.layout_no_wrap(value.to_owned(), FontId::monospace(29.0), accent);
    let value_width = value_galley.size().x;
    p.galley(
        Pos2::new(rect.left() + 18.0, rect.top() + 33.0),
        value_galley,
        accent,
    );
    if !unit.is_empty() {
        p.text(
            Pos2::new(rect.left() + 22.0 + value_width, rect.top() + 51.0),
            Align2::LEFT_TOP,
            unit,
            FontId::proportional(10.0),
            MUTED,
        );
    }

    p.text(
        Pos2::new(rect.left() + 18.0, rect.bottom() - 14.0),
        Align2::LEFT_BOTTOM,
        caption,
        FontId::proportional(10.0),
        FAINT,
    );
}
