//! Bend & vibrato screen: a scrolling pitch-deviation plot.
//!
//! Audio analysis is not wired up yet. The curve is fed by a synthetic signal
//! (`demo_signal`) that performs bends and vibrato on a loop, so the whole
//! plotting pipeline and the live readouts can be built and tested. Only the
//! sample source needs to change once a real pitch tracker exists.

use std::collections::VecDeque;

use eframe::egui::{self, Align, Align2, FontId, Layout, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use egui_plot::{HLine, Line, LineStyle, Plot, PlotBounds, PlotPoints, Points, VLine};

use crate::theme::*;
use crate::widgets;

const SAMPLE_HZ: f64 = 120.0;
const HISTORY_SECS: f64 = 24.0;
const VIBRATO_STATS_WINDOW: f64 = 0.8;

#[derive(Clone, Copy)]
struct VibratoStats {
    rate_hz: f32,
    depth_cents: f32,
}

pub struct CurveScreen {
    running: bool,
    time: f64,
    next_sample: f64,
    samples: VecDeque<[f64; 2]>,
    window: f32,
    range: f32,
    show_targets: bool,
    area_fill: bool,
}

impl Default for CurveScreen {
    fn default() -> Self {
        Self {
            running: true,
            time: 0.0,
            next_sample: 0.0,
            samples: VecDeque::new(),
            window: 8.0,
            range: 2.5,
            show_targets: true,
            area_fill: true,
        }
    }
}

// ---------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------

impl CurveScreen {
    pub fn ui(&mut self, ui: &mut Ui) {
        self.advance(ui);
        if self.running {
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
                        self.plot_card(ui);
                        ui.add_space(16.0);
                        self.stats_row(ui);
                    },
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(sidebar_width, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(sidebar_width);
                        self.transport_card(ui);
                        ui.add_space(16.0);
                        self.display_card(ui);
                    },
                );
            });
        } else {
            self.plot_card(ui);
            ui.add_space(16.0);
            self.stats_row(ui);
            ui.add_space(16.0);
            self.transport_card(ui);
            ui.add_space(16.0);
            self.display_card(ui);
        }
    }

    fn advance(&mut self, ui: &Ui) {
        if !self.running {
            return;
        }

        let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05) as f64;
        self.time += dt;

        while self.next_sample <= self.time {
            let t = self.next_sample;
            self.samples.push_back([t, demo_signal(t)]);
            self.next_sample += 1.0 / SAMPLE_HZ;
        }

        let cutoff = self.time - HISTORY_SECS;
        while let Some(front) = self.samples.front() {
            if front[0] < cutoff {
                self.samples.pop_front();
            } else {
                break;
            }
        }
    }

    fn clear(&mut self) {
        self.time = 0.0;
        self.next_sample = 0.0;
        self.samples.clear();
    }

    fn visible_bounds(&self) -> (f64, f64) {
        let window = self.window as f64;
        let x1 = self.time.max(window);
        (x1 - window, x1)
    }

    fn current(&self) -> Option<f32> {
        self.samples.back().map(|p| p[1] as f32)
    }

    fn peak(&self) -> Option<f32> {
        let x0 = self.visible_bounds().0;
        let mut peak: f32 = 0.0;
        let mut any = false;
        for p in self.samples.iter().rev() {
            if p[0] < x0 {
                break;
            }
            any = true;
            peak = peak.max(p[1].abs() as f32);
        }
        any.then_some(peak)
    }

    /// Very small detector used for the readout only: measures oscillation
    /// depth and zero-crossing rate of the most recent samples.
    fn vibrato(&self) -> Option<VibratoStats> {
        let start = self.time - VIBRATO_STATS_WINDOW;
        let recent: Vec<&[f64; 2]> = self.samples.iter().filter(|p| p[0] >= start).collect();
        if recent.len() < 8 {
            return None;
        }

        let first = recent.first()?[0];
        let last = recent.last()?[0];
        let span = last - first;
        if span < 0.25 {
            return None;
        }

        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for p in &recent {
            min = min.min(p[1]);
            max = max.max(p[1]);
        }
        let depth = (max - min) * 0.5;
        if depth < 0.02 {
            return None;
        }

        let mid = (max + min) * 0.5;
        let mut crossings = 0;
        let mut last_sign = 0i8;
        for p in &recent {
            let v = p[1] - mid;
            let sign = if v > 0.0 {
                1
            } else if v < 0.0 {
                -1
            } else {
                0
            };
            if sign != 0 {
                if last_sign != 0 && sign != last_sign {
                    crossings += 1;
                }
                last_sign = sign;
            }
        }
        if crossings < 2 {
            return None;
        }

        Some(VibratoStats {
            rate_hz: crossings as f32 / (2.0 * span as f32),
            depth_cents: (depth * 100.0) as f32,
        })
    }

    // -- Layout blocks ------------------------------------------------------

    fn plot_card(&mut self, ui: &mut Ui) {
        raised_card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::section_label(ui, "PITCH DEVIATION");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::status_chip(
                        ui,
                        if self.running { GREEN } else { AMBER },
                        if self.running { "LIVE" } else { "PAUSED" },
                    );
                    ui.add_space(10.0);
                    paint_legend(ui);
                });
            });

            ui.add_space(6.0);

            let (x0, x1) = self.visible_bounds();
            let range = self.range as f64;
            let samples = &self.samples;
            let playhead = self.time;
            let show_targets = self.show_targets;
            let area_fill = self.area_fill;

            Plot::new("bend_vibrato_plot")
                .height(340.0)
                .allow_zoom(false)
                .allow_scroll(false)
                .allow_drag(false)
                .allow_boxed_zoom(false)
                .allow_double_click_reset(false)
                .show_background(true)
                .show_axes([true, true])
                .show_grid([true, true])
                .grid_color(alpha(BORDER, 170))
                .show_crosshair(true)
                .x_axis_label("TIME · S")
                .y_axis_label("SEMITONES")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([x0, -range], [x1, range]));

                    if show_targets {
                        for value in [-2.0_f64, -1.0, 1.0, 2.0] {
                            let (color, style) = if value.abs() > 1.0 {
                                (alpha(MUTED, 55), LineStyle::dotted_dense())
                            } else {
                                (alpha(MUTED, 85), LineStyle::dashed_dense())
                            };
                            plot_ui.hline(
                                HLine::new(format!("target {value}"), value)
                                    .color(color)
                                    .width(1.0)
                                    .style(style),
                            );
                        }
                    }

                    plot_ui.hline(HLine::new("zero", 0.0).color(alpha(GREEN, 95)).width(1.0));
                    plot_ui.vline(
                        VLine::new("playhead", playhead)
                            .color(alpha(ACCENT, 70))
                            .width(1.0)
                            .style(LineStyle::dotted_dense()),
                    );

                    let visible: Vec<[f64; 2]> =
                        samples.iter().copied().filter(|p| p[0] >= x0).collect();
                    if visible.len() >= 2 {
                        let mut line = Line::new("pitch", PlotPoints::new(visible))
                            .color(ACCENT)
                            .width(2.0);
                        if area_fill {
                            line = line.fill(0.0).fill_alpha(0.08);
                        }
                        plot_ui.line(line);
                    }

                    if let Some(last) = samples.back() {
                        plot_ui.points(
                            Points::new("current", vec![[last[0], last[1]]])
                                .color(ACCENT)
                                .radius(4.0),
                        );
                    }
                });
        });
    }

    fn stats_row(&self, ui: &mut Ui) {
        let current = self
            .current()
            .map(|v| if v.abs() < 0.005 { 0.0 } else { v });
        let peak = self.peak();
        let vibrato = self.vibrato();

        let gap = 14.0;
        let tile_width = (ui.available_width() - gap * 2.0) / 3.0;

        let current_value = current
            .map(|v| format!("{v:+.2}"))
            .unwrap_or_else(|| "—".to_owned());
        let current_caption = current
            .map(|v| format!("{:+.0} cents", v * 100.0))
            .unwrap_or_else(|| "waiting for signal".to_owned());

        let peak_value = peak
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "—".to_owned());
        let peak_caption = format!("peak over {:.0} s window", self.window);

        let (vib_value, vib_unit, vib_caption) = if let Some(v) = vibrato {
            (
                format!("{:.1}", v.rate_hz),
                "HZ",
                format!("±{:.0} cents depth", v.depth_cents),
            )
        } else {
            ("—".to_owned(), "", "no vibrato detected".to_owned())
        };

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            widgets::stat_tile(
                ui,
                tile_width,
                "CURRENT DEVIATION",
                &current_value,
                if current.is_some() { "ST" } else { "" },
                &current_caption,
                ACCENT,
            );
            widgets::stat_tile(
                ui,
                tile_width,
                "PEAK BEND",
                &peak_value,
                if peak.is_some() { "ST" } else { "" },
                &peak_caption,
                AMBER,
            );
            widgets::stat_tile(
                ui,
                tile_width,
                "VIBRATO",
                &vib_value,
                vib_unit,
                &vib_caption,
                VIOLET,
            );
        });
    }

    fn transport_card(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            widgets::section_label(ui, "CAPTURE");
            ui.add_space(2.0);

            ui.horizontal(|ui| {
                let color = if self.running { GREEN } else { FAINT };
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.5, color);
                ui.label(
                    RichText::new(if self.running { "SAMPLING" } else { "PAUSED" })
                        .size(9.5)
                        .color(color),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("SYNTHETIC INPUT").size(8.5).color(AMBER));
                });
            });

            ui.add_space(2.0);
            if widgets::primary_button(
                ui,
                if self.running { "Pause" } else { "Resume" },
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

            ui.add_space(4.0);
            if widgets::ghost_button(ui, "Clear session", ui.available_width()).clicked() {
                self.clear();
                if self.running {
                    ui.ctx().request_repaint();
                }
            }

            widgets::divider(ui);
            widgets::kv_row(ui, "Samples", &self.samples.len().to_string(), TEXT);
            widgets::kv_row(ui, "Window", &format!("{:.1} s", self.window), MUTED);
            widgets::kv_row(ui, "Source", "demo generator", AMBER);
            ui.add_space(2.0);
            ui.label(
                RichText::new(
                    "Audio capture is not wired up yet — the plot is fed by a synthetic bend & vibrato signal.",
                )
                .size(10.0)
                .color(FAINT),
            );
        });
    }

    fn display_card(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            widgets::section_label(ui, "DISPLAY");
            ui.add_space(2.0);

            slider_header(ui, "Time window", &format!("{:.1} s", self.window));
            ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(100.0);
            ui.add(
                egui::Slider::new(&mut self.window, 3.0..=12.0)
                    .show_value(false)
                    .step_by(0.5)
                    .trailing_fill(true),
            );

            ui.add_space(4.0);
            slider_header(ui, "Pitch range", &format!("± {:.1} st", self.range));
            ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(100.0);
            ui.add(
                egui::Slider::new(&mut self.range, 1.0..=4.0)
                    .show_value(false)
                    .step_by(0.5)
                    .trailing_fill(true),
            );

            ui.add_space(6.0);
            widgets::switch_row(ui, &mut self.show_targets, "Target lines", "");
            widgets::switch_row(ui, &mut self.area_fill, "Area fill", "");
        });
    }
}

// ---------------------------------------------------------------------------
// Painting helpers
// ---------------------------------------------------------------------------

fn paint_legend(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(82.0, 14.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    p.line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.left() + 16.0, y)],
        Stroke::new(2.0, ACCENT),
    );
    p.circle_filled(Pos2::new(rect.left() + 8.0, y), 2.2, ACCENT);
    p.text(
        Pos2::new(rect.left() + 22.0, y),
        Align2::LEFT_CENTER,
        "SEMITONES",
        FontId::proportional(8.5),
        FAINT,
    );
}

fn slider_header(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(11.0).color(TEXT).monospace());
        });
    });
}

// ---------------------------------------------------------------------------
// Synthetic bend / vibrato signal (UI preview only)
// ---------------------------------------------------------------------------

fn smoothstep(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn segment_ramp(t: f64, start: f64, end: f64, from: f64, to: f64) -> f64 {
    from + (to - from) * smoothstep((t - start) / (end - start))
}

fn vibrato_window(t: f64, start: f64, end: f64, freq: f64, amp: f64, fade: f64) -> f64 {
    if t < start || t > end {
        return 0.0;
    }
    let fade_in = smoothstep((t - start) / fade);
    let fade_out = 1.0 - smoothstep((t - (end - fade)) / fade);
    let env = fade_in.min(fade_out);
    (std::f64::consts::TAU * freq * (t - start)).sin() * amp * env
}

fn demo_signal(time: f64) -> f64 {
    let t = (time + 1.4).rem_euclid(18.0);

    let center = if t < 2.0 {
        0.0
    } else if t < 2.6 {
        segment_ramp(t, 2.0, 2.6, 0.0, 2.0)
    } else if t < 5.2 {
        2.0
    } else if t < 5.8 {
        segment_ramp(t, 5.2, 5.8, 2.0, 0.0)
    } else if t < 6.4 {
        0.0
    } else if t < 7.0 {
        segment_ramp(t, 6.4, 7.0, 0.0, 1.0)
    } else if t < 8.8 {
        1.0
    } else if t < 9.4 {
        segment_ramp(t, 8.8, 9.4, 1.0, 0.0)
    } else if t < 10.8 {
        0.0
    } else if t < 11.4 {
        segment_ramp(t, 10.8, 11.4, 0.0, -0.5)
    } else if t < 12.8 {
        -0.5
    } else if t < 13.4 {
        segment_ramp(t, 12.8, 13.4, -0.5, 0.0)
    } else if t < 14.3 {
        0.0
    } else if t < 14.8 {
        segment_ramp(t, 14.3, 14.8, 0.0, 1.5)
    } else if t < 15.4 {
        1.5
    } else if t < 15.9 {
        segment_ramp(t, 15.4, 15.9, 1.5, 0.0)
    } else {
        0.0
    };

    let vibrato = vibrato_window(t, 2.9, 5.1, 5.4, 0.22, 0.35)
        + vibrato_window(t, 7.2, 8.7, 4.2, 0.13, 0.30)
        + vibrato_window(t, 11.6, 12.7, 6.1, 0.10, 0.25)
        + vibrato_window(t, 16.2, 17.4, 5.0, 0.07, 0.30);

    let noise = (t * 43.0).sin() * 0.004 + (t * 71.0 + 1.3).sin() * 0.003;

    center + vibrato + noise
}
