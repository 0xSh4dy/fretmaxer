//! Tuner screen: preset selection, reference pitch and a live cents gauge.
//!
//! Audio analysis is not wired up yet. While the demo is running the gauge is
//! driven by a synthetic "string settling" signal (`demo_cents`), which can be
//! replaced by a real pitch detector later without touching the UI.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, Pos2, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use crate::theme::*;
use crate::widgets;

const DEMO_SEGMENT: f64 = 4.5;

// ---------------------------------------------------------------------------
// Presets
// ---------------------------------------------------------------------------

struct TuningPreset {
    name: &'static str,
    detail: &'static str,
    notes: [&'static str; 6],
    midi: [u8; 6],
}

const PRESETS: [TuningPreset; 6] = [
    TuningPreset {
        name: "Standard",
        detail: "E2  A2  D3  G3  B3  E4",
        notes: ["E2", "A2", "D3", "G3", "B3", "E4"],
        midi: [40, 45, 50, 55, 59, 64],
    },
    TuningPreset {
        name: "Drop D",
        detail: "D2  A2  D3  G3  B3  E4",
        notes: ["D2", "A2", "D3", "G3", "B3", "E4"],
        midi: [38, 45, 50, 55, 59, 64],
    },
    TuningPreset {
        name: "Half Step Down",
        detail: "Eb2 Ab2 Db3 Gb3 Bb3 Eb4",
        notes: ["Eb2", "Ab2", "Db3", "Gb3", "Bb3", "Eb4"],
        midi: [39, 44, 49, 54, 58, 63],
    },
    TuningPreset {
        name: "Open G",
        detail: "D2  G2  D3  G3  B3  D4",
        notes: ["D2", "G2", "D3", "G3", "B3", "D4"],
        midi: [38, 43, 50, 55, 59, 62],
    },
    TuningPreset {
        name: "DADGAD",
        detail: "D2  A2  D3  G3  A3  D4",
        notes: ["D2", "A2", "D3", "G3", "A3", "D4"],
        midi: [38, 45, 50, 55, 57, 62],
    },
    TuningPreset {
        name: "Open D",
        detail: "D2  A2  D3  F#3 A3  D4",
        notes: ["D2", "A2", "D3", "F#3", "A3", "D4"],
        midi: [38, 45, 50, 54, 57, 62],
    },
];

fn note_freq(midi: u8, a4: f32) -> f32 {
    a4 * 2.0_f32.powf((midi as f32 - 69.0) / 12.0)
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum TuneState {
    Idle,
    InTune,
    Flat,
    Sharp,
}

impl TuneState {
    fn label(self) -> &'static str {
        match self {
            Self::Idle => "IDLE",
            Self::InTune => "IN TUNE",
            Self::Flat => "FLAT",
            Self::Sharp => "SHARP",
        }
    }

    fn color(self) -> Color32 {
        match self {
            Self::Idle => FAINT,
            Self::InTune => GREEN,
            Self::Flat | Self::Sharp => AMBER,
        }
    }
}

pub struct TunerScreen {
    preset: usize,
    selected_string: usize,
    a4: f32,
    auto_detect: bool,
    threshold: f32,
    running: bool,
    time: f64,
}

impl Default for TunerScreen {
    fn default() -> Self {
        Self {
            preset: 0,
            selected_string: 0,
            a4: 440.0,
            auto_detect: true,
            threshold: 5.0,
            running: true,
            time: 0.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------

impl TunerScreen {
    pub fn ui(&mut self, ui: &mut Ui) {
        if self.running {
            self.time += ui.input(|i| i.stable_dt).clamp(0.0, 0.05) as f64;
            ui.ctx().request_repaint();
        }

        let total_width = ui.available_width();
        let sidebar_width = 324.0;
        let gap = 18.0;

        if total_width >= 900.0 {
            let main_width = total_width - sidebar_width - gap;
            let height = ui.available_height();

            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(main_width, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(main_width);
                        self.hero(ui);
                        ui.add_space(16.0);
                        self.tuning_card(ui);
                    },
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(sidebar_width, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(sidebar_width);
                        self.input_card(ui);
                        ui.add_space(16.0);
                        self.strings_card(ui);
                    },
                );
            });
        } else {
            self.hero(ui);
            ui.add_space(16.0);
            self.tuning_card(ui);
            ui.add_space(16.0);
            self.input_card(ui);
            ui.add_space(16.0);
            self.strings_card(ui);
        }
    }

    fn active_string(&self) -> usize {
        if self.running && self.auto_detect {
            ((self.time / DEMO_SEGMENT) as usize) % 6
        } else {
            self.selected_string
        }
    }

    /// Synthetic stand-in for a real pitch detector. Every segment a new
    /// "pluck" starts slightly out of tune and settles toward zero.
    fn demo_cents(&self) -> f32 {
        if !self.running {
            return 0.0;
        }

        let segment = (self.time / DEMO_SEGMENT).floor();
        let t = (self.time % DEMO_SEGMENT) as f32;
        let seed = (segment * 0.618_033_988_75 + self.active_string() as f64 * 0.414_213_562_37)
            .fract() as f32;

        let initial = (seed - 0.5) * 46.0;
        let wobble = (t * 3.6 + seed * std::f32::consts::TAU).sin() * 2.2;
        let decay = (-t * 1.05).exp();

        (initial + wobble) * decay
    }

    fn tune_state(&self, cents: f32) -> TuneState {
        if !self.running {
            TuneState::Idle
        } else if cents.abs() <= self.threshold {
            TuneState::InTune
        } else if cents < 0.0 {
            TuneState::Flat
        } else {
            TuneState::Sharp
        }
    }

    // -- Layout blocks ------------------------------------------------------

    fn hero(&mut self, ui: &mut Ui) {
        raised_card_frame().show(ui, |ui| {
            let active = self.active_string();
            let cents = self.demo_cents();
            let state = self.tune_state(cents);
            let preset = &PRESETS[self.preset];

            ui.horizontal(|ui| {
                widgets::section_label(ui, "LIVE TUNER");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::status_chip(ui, state.color(), state.label());
                });
            });

            ui.add_space(6.0);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 102.0), Sense::hover());
            self.paint_hero(ui, rect, active, cents, state);

            ui.add_space(2.0);
            let (gauge_rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 74.0), Sense::hover());
            paint_gauge(
                ui.painter(),
                gauge_rect,
                cents,
                self.threshold,
                state.color(),
                self.running,
            );

            ui.add_space(6.0);
            widgets::divider(ui);
            ui.add_space(5.0);

            let gap = 8.0;
            let chip_width = ((ui.available_width() - gap * 5.0) / 6.0).max(40.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, label) in preset.notes.iter().enumerate() {
                    if string_chip(ui, chip_width, i == active, label).clicked() {
                        self.selected_string = i;
                        self.auto_detect = false;
                    }
                }
            });
        });
    }

    fn paint_hero(&self, ui: &Ui, rect: Rect, string_idx: usize, cents: f32, state: TuneState) {
        let preset = &PRESETS[self.preset];
        let note = preset.notes[string_idx];
        let (pitch_class, octave) = note.split_at(note.len() - 1);
        let p = ui.painter();

        let note_color = if self.running { TEXT } else { alpha(TEXT, 100) };

        soft_glow(
            p,
            Pos2::new(rect.left() + 34.0, rect.center().y + 2.0),
            64.0,
            alpha(ACCENT, 30),
        );

        let note_rect = p.text(
            Pos2::new(rect.left(), rect.center().y + 2.0),
            Align2::LEFT_CENTER,
            pitch_class,
            FontId::proportional(76.0),
            note_color,
        );
        p.text(
            Pos2::new(note_rect.right() + 2.0, note_rect.bottom() - 16.0),
            Align2::LEFT_CENTER,
            octave,
            FontId::proportional(20.0),
            MUTED,
        );

        let target = note_freq(preset.midi[string_idx], self.a4);
        let detected = if self.running {
            Some(target * (cents / 1200.0).exp2())
        } else {
            None
        };

        let stat_x = note_rect.right() + 64.0;
        paint_mini_stat(
            p,
            Pos2::new(stat_x, rect.center().y - 15.0),
            "TARGET",
            &format!("{target:.2} Hz"),
            MUTED,
            TEXT,
        );
        paint_mini_stat(
            p,
            Pos2::new(stat_x, rect.center().y + 13.0),
            "DETECTED",
            &detected
                .map(|f| format!("{f:.2} Hz"))
                .unwrap_or_else(|| "—".to_owned()),
            FAINT,
            if self.running { TEXT } else { FAINT },
        );

        let cents_text = if self.running {
            format!("{:+.1}", if cents.abs() < 0.05 { 0.0 } else { cents })
        } else {
            "—".to_owned()
        };
        let cents_color = if self.running { state.color() } else { FAINT };
        let value_rect = p.text(
            Pos2::new(rect.right(), rect.center().y - 4.0),
            Align2::RIGHT_CENTER,
            cents_text,
            FontId::monospace(42.0),
            cents_color,
        );
        p.text(
            Pos2::new(rect.right(), value_rect.bottom() + 8.0),
            Align2::RIGHT_CENTER,
            "CENTS",
            FontId::proportional(9.0),
            FAINT,
        );
    }

    fn tuning_card(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::section_label(ui, "TUNING PRESET");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} · 6 STRINGS",
                            PRESETS[self.preset].name.to_uppercase()
                        ))
                        .size(9.0)
                        .color(FAINT),
                    );
                });
            });

            ui.add_space(4.0);

            let gap = 10.0;
            let option_width = (ui.available_width() - gap * 2.0) / 3.0;
            for row in 0..2 {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for col in 0..3 {
                        let idx = row * 3 + col;
                        let preset = &PRESETS[idx];
                        if widgets::option_card(
                            ui,
                            option_width,
                            self.preset == idx,
                            preset.name,
                            preset.detail,
                        )
                        .clicked()
                        {
                            self.preset = idx;
                        }
                    }
                });
            }

            widgets::divider(ui);
            ui.add_space(2.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("REFERENCE PITCH").size(9.0).color(FAINT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("A4  {:.1} Hz", self.a4))
                            .size(11.0)
                            .color(ACCENT)
                            .monospace(),
                    );
                });
            });
            ui.add_space(2.0);

            ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(100.0);
            ui.add(
                egui::Slider::new(&mut self.a4, 430.0..=450.0)
                    .show_value(false)
                    .trailing_fill(true),
            );
            ui.horizontal(|ui| {
                ui.label(RichText::new("430 Hz").size(8.5).color(FAINT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("450 Hz").size(8.5).color(FAINT));
                });
            });
        });
    }

    fn input_card(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            widgets::section_label(ui, "INPUT");
            ui.add_space(2.0);

            let (label, color) = if self.running {
                ("LISTENING", GREEN)
            } else {
                ("IDLE", FAINT)
            };
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.5, color);
                ui.label(RichText::new(label).size(9.5).color(color));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("SYNTHETIC INPUT").size(8.5).color(AMBER));
                });
            });

            ui.add_space(2.0);
            if widgets::primary_button(
                ui,
                if self.running {
                    "Pause demo"
                } else {
                    "Start demo"
                },
                Some(self.running),
                ui.available_width(),
            )
            .clicked()
            {
                self.running = !self.running;
                if self.running {
                    ui.ctx().request_repaint();
                }
            }

            ui.add_space(2.0);
            widgets::switch_row(
                ui,
                &mut self.auto_detect,
                "Auto-detect string",
                "Follow the strongest pitch in the input.",
            );

            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("In-tune threshold").size(11.0).color(MUTED));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("±{:.0}¢", self.threshold))
                            .size(11.0)
                            .color(TEXT)
                            .monospace(),
                    );
                });
            });
            ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(100.0);
            ui.add(
                egui::Slider::new(&mut self.threshold, 1.0..=15.0)
                    .show_value(false)
                    .trailing_fill(true),
            );

            widgets::divider(ui);
            ui.label(
                RichText::new(
                    "Audio capture is not wired up yet — this screen previews the tuner with a synthetic signal.",
                )
                .size(10.0)
                .color(FAINT),
            );
        });
    }

    fn strings_card(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            widgets::section_label(ui, "STRING REFERENCE");
            ui.add_space(2.0);

            let preset = &PRESETS[self.preset];

            for i in 0..6 {
                let width = ui.available_width();
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
                let response = response.on_hover_cursor(CursorIcon::PointingHand);
                if response.clicked() {
                    self.selected_string = i;
                    self.auto_detect = false;
                }

                let active = i == self.active_string();
                let hovered = response.hovered();
                let p = ui.painter();

                if active {
                    p.rect(
                        rect.shrink2(Vec2::new(0.0, 1.0)),
                        CornerRadius::same(8),
                        alpha(ACCENT, 10),
                        Stroke::new(1.0, alpha(ACCENT, 45)),
                        StrokeKind::Inside,
                    );
                } else if hovered {
                    p.rect(
                        rect.shrink2(Vec2::new(0.0, 1.0)),
                        CornerRadius::same(8),
                        alpha(TEXT, 5),
                        Stroke::NONE,
                        StrokeKind::Inside,
                    );
                }

                let number_center = Pos2::new(rect.left() + 14.0, rect.center().y);
                p.circle_stroke(
                    number_center,
                    9.0,
                    Stroke::new(1.0, if active { alpha(ACCENT, 130) } else { BORDER }),
                );
                p.text(
                    number_center,
                    Align2::CENTER_CENTER,
                    (6 - i).to_string(),
                    FontId::monospace(9.5),
                    if active { ACCENT } else { FAINT },
                );

                p.text(
                    Pos2::new(rect.left() + 32.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    preset.notes[i],
                    FontId::monospace(12.5),
                    if active { TEXT } else { MUTED },
                );
                p.text(
                    Pos2::new(rect.right() - 6.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    format!("{:.2}", note_freq(preset.midi[i], self.a4)),
                    FontId::monospace(11.0),
                    if active { ACCENT } else { MUTED },
                );
            }

            ui.add_space(2.0);
            ui.label(
                RichText::new("Targets follow the preset and reference pitch.")
                    .size(9.5)
                    .color(FAINT),
            );
        });
    }
}

// ---------------------------------------------------------------------------
// Custom painting
// ---------------------------------------------------------------------------

fn paint_mini_stat(
    painter: &egui::Painter,
    anchor: Pos2,
    label: &str,
    value: &str,
    label_color: Color32,
    value_color: Color32,
) {
    painter.text(
        anchor,
        Align2::LEFT_TOP,
        label,
        FontId::proportional(8.5),
        label_color,
    );
    painter.text(
        anchor + Vec2::new(0.0, 13.0),
        Align2::LEFT_TOP,
        value,
        FontId::monospace(12.5),
        value_color,
    );
}

fn paint_gauge(
    painter: &egui::Painter,
    rect: Rect,
    cents: f32,
    threshold: f32,
    color: Color32,
    running: bool,
) {
    let left = rect.left() + 10.0;
    let right = rect.right() - 10.0;
    let width = (right - left).max(1.0);
    let y = rect.top() + 38.0;
    let x_of = |c: f32| left + (c.clamp(-50.0, 50.0) + 50.0) / 100.0 * width;

    // In-tune window.
    let zone = Rect::from_min_max(
        Pos2::new(x_of(-threshold), y - 7.0),
        Pos2::new(x_of(threshold), y + 7.0),
    );
    painter.rect_filled(zone, CornerRadius::same(5), alpha(GREEN, 26));

    // Rail.
    painter.line_segment(
        [Pos2::new(left, y), Pos2::new(right, y)],
        Stroke::new(1.5, BORDER_STRONG),
    );

    // Ticks and labels.
    for c in (-50..=50).step_by(5) {
        let major = c % 25 == 0;
        let x = x_of(c as f32);
        let len = if major { 7.0 } else { 3.5 };
        painter.line_segment(
            [Pos2::new(x, y - 2.0), Pos2::new(x, y + len)],
            Stroke::new(1.0, if major { MUTED } else { alpha(FAINT, 150) }),
        );
        if major {
            let text = if c > 0 {
                format!("+{c}")
            } else {
                c.to_string()
            };
            painter.text(
                Pos2::new(x, y + len + 5.0),
                Align2::CENTER_TOP,
                text,
                FontId::proportional(9.0),
                MUTED,
            );
        }
    }

    // Center marker.
    painter.line_segment(
        [
            Pos2::new(x_of(0.0), y - 10.0),
            Pos2::new(x_of(0.0), y + 10.0),
        ],
        Stroke::new(1.5, alpha(GREEN, 130)),
    );

    // Needle.
    let needle_color = if running { color } else { MUTED };
    let x = x_of(if running { cents } else { 0.0 });
    painter.circle_filled(Pos2::new(x, y - 26.0), 9.0, alpha(needle_color, 28));
    painter.line_segment(
        [Pos2::new(x, y + 8.0), Pos2::new(x, y - 26.0)],
        Stroke::new(2.5, needle_color),
    );
    painter.circle_filled(Pos2::new(x, y - 26.0), 3.5, needle_color);
}

fn string_chip(ui: &mut Ui, width: f32, active: bool, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();

    let fill = if active {
        alpha(ACCENT, 20)
    } else if hovered {
        alpha(TEXT, 6)
    } else {
        CARD_INNER
    };
    let stroke = if active {
        Stroke::new(1.0, alpha(ACCENT, 120))
    } else {
        Stroke::new(1.0, BORDER)
    };
    let text_color = if active {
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
    p.text(
        Pos2::new(
            rect.center().x,
            rect.center().y - if active { 2.0 } else { 0.0 },
        ),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.0),
        text_color,
    );
    if active {
        p.circle_filled(Pos2::new(rect.center().x, rect.bottom() - 6.0), 1.5, ACCENT);
    }

    response
}
