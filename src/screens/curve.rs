//! Scrolling input-amplitude plot fed from recorded audio samples.

use std::collections::VecDeque;

use eframe::egui::{self, Align, Align2, FontId, Layout, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use egui_plot::{
    CoordinatesFormatter, Corner, HLine, Line, LineStyle, Plot, PlotBounds, PlotPoints, Points,
    VLine,
};

use crate::audio::{self, AudioMode, RecordedAudioInfo};
use crate::theme::*;
use crate::widgets;

const HISTORY_SECS: f64 = 24.0;
const MAX_PLOT_POINTS: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimeUnit {
    Seconds,
    Milliseconds,
}

impl TimeUnit {
    fn factor(self) -> f64 {
        match self {
            Self::Seconds => 1.0,
            Self::Milliseconds => 1_000.0,
        }
    }

    fn axis_label(self) -> &'static str {
        match self {
            Self::Seconds => "TIME · S",
            Self::Milliseconds => "TIME · MS",
        }
    }
}

pub struct CurveScreen {
    running: bool,
    /// `[time_secs, amplitude]` pairs, relative to `origin`.
    samples: VecDeque<[f64; 2]>,
    /// Absolute index of the next ring sample to ingest.
    next_index: u64,
    /// Absolute time of the newest ingested sample.
    playhead: f64,
    /// Absolute time mapped to x = 0.
    origin: f64,
    input_mode: AudioMode,
    scratch: Vec<f32>,
    /// Actual capture rate; 0 until the first sample batch arrives.
    active_rate: u32,
    auto_sample_rate: bool,
    time_unit: TimeUnit,
    window: f32,
    range: f32,
    auto_range: bool,
    show_targets: bool,
    area_fill: bool,
}

impl Default for CurveScreen {
    fn default() -> Self {
        Self {
            running: true,
            samples: VecDeque::new(),
            next_index: 0,
            playhead: 0.0,
            origin: 0.0,
            input_mode: AudioMode::Mono,
            scratch: Vec::new(),
            active_rate: 0,
            auto_sample_rate: true,
            time_unit: TimeUnit::Seconds,
            window: 8.0,
            range: 1.0,
            auto_range: true,
            show_targets: true,
            area_fill: true,
        }
    }
}

// ---------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------

impl CurveScreen {
    pub fn ingest(&mut self, info: &RecordedAudioInfo) {
        self.input_mode = info.mode;

        if self.active_rate == 0 {
            self.active_rate = info.sample_rate;
        } else if info.sample_rate != self.active_rate {
            self.samples.clear();
            self.next_index = info.stream_start.min(info.data.written());
            self.origin = self.next_index as f64 / info.sample_rate as f64;
            self.playhead = 0.0;
            self.active_rate = info.sample_rate;
        }

        if !self.running {
            return;
        }

        let written = info.data.written();
        let first = info.data.first_index();

        if self.next_index < first {
            // Unread samples were overwritten; resume from the oldest one left
            // and keep the history already built.
            self.next_index = first;
        }
        if self.next_index >= written {
            return;
        }

        let start = info.data.copy_since(self.next_index, &mut self.scratch);
        let sample_rate = self.active_rate as f64;
        let origin = self.origin;

        for (offset, &sample) in self.scratch.iter().enumerate() {
            let abs_time = (start + offset as u64) as f64 / sample_rate;
            self.samples.push_back([abs_time - origin, sample as f64]);
        }

        self.next_index = written;
        self.playhead = (written - 1) as f64 / sample_rate - origin;

        let cutoff = self.playhead - HISTORY_SECS;
        while let Some(front) = self.samples.front() {
            if front[0] < cutoff {
                self.samples.pop_front();
            } else {
                break;
            }
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, requested_rate: &mut u32) {
        if self.running {
            ui.ctx().request_repaint();
        }

        let total_width = ui.available_width();
        let sidebar_width = 324.0;
        let gap = 18.0;
        let (peak, rms) = self.peak_and_rms();

        if total_width >= 900.0 {
            let main_width = total_width - sidebar_width - gap;
            let height = ui.available_height();

            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(main_width, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(main_width);
                        self.plot_card(ui, peak);
                        ui.add_space(16.0);
                        self.stats_row(ui, peak, rms);
                    },
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(sidebar_width, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(sidebar_width);
                        self.transport_card(ui, requested_rate);
                        ui.add_space(16.0);
                        self.display_card(ui);
                    },
                );
            });
        } else {
            self.plot_card(ui, peak);
            ui.add_space(16.0);
            self.stats_row(ui, peak, rms);
            ui.add_space(16.0);
            self.transport_card(ui, requested_rate);
            ui.add_space(16.0);
            self.display_card(ui);
        }
    }

    fn clear(&mut self) {
        self.samples.clear();
        // The next captured sample becomes x = 0.
        let rate = if self.active_rate == 0 {
            audio::DEFAULT_SAMPLE_RATE
        } else {
            self.active_rate
        };
        self.origin = self.next_index as f64 / rate as f64;
        self.playhead = 0.0;
    }

    fn visible_bounds(&self) -> (f64, f64) {
        let window = self.window as f64;
        let x1 = self.playhead.max(window);
        (x1 - window, x1)
    }

    fn display_range(&self, peak: Option<f32>) -> f64 {
        if self.auto_range {
            (peak.unwrap_or(0.0) as f64 * 1.2).max(0.05)
        } else {
            self.range as f64
        }
    }

    fn visible_samples(&self) -> impl Iterator<Item = &[f64; 2]> + '_ {
        let x0 = self.visible_bounds().0;
        let start = self.samples.partition_point(|p| p[0] < x0);
        self.samples.range(start..)
    }

    fn current(&self) -> Option<f32> {
        self.samples.back().map(|p| p[1] as f32)
    }

    fn peak_and_rms(&self) -> (Option<f32>, Option<f32>) {
        let mut any = false;
        let mut peak = 0.0f32;
        let mut sum_sq = 0.0f64;
        let mut count = 0usize;
        for p in self.visible_samples() {
            let v = p[1];
            any = true;
            peak = peak.max(v.abs() as f32);
            sum_sq += v * v;
            count += 1;
        }
        let rms = (count > 0).then(|| (sum_sq / count as f64).sqrt() as f32);
        (any.then_some(peak), rms)
    }

    fn history_secs(&self) -> f64 {
        match (self.samples.front(), self.samples.back()) {
            (Some(first), Some(last)) => (last[0] - first[0]).max(0.0),
            _ => 0.0,
        }
    }

    /// Caps the point count, keeping a min/max envelope per bucket.
    fn plot_points(&self, x0: f64) -> Vec<[f64; 2]> {
        let len = self.samples.len();
        let start = self.samples.partition_point(|p| p[0] < x0);
        let count = len - start;
        if count == 0 {
            return Vec::new();
        }
        if count <= MAX_PLOT_POINTS {
            return self.samples.range(start..).copied().collect();
        }

        let buckets = MAX_PLOT_POINTS / 2;
        let bucket_len = count.div_ceil(buckets);
        let mut points = Vec::with_capacity(buckets * 2);
        let mut bucket_time = 0.0;
        let mut lo = 0.0;
        let mut hi = 0.0;
        let mut in_bucket = 0usize;
        for p in self.samples.range(start..) {
            if in_bucket == 0 {
                bucket_time = p[0];
                lo = p[1];
                hi = p[1];
            } else {
                lo = lo.min(p[1]);
                hi = hi.max(p[1]);
            }
            in_bucket += 1;
            if in_bucket == bucket_len {
                points.push([bucket_time, lo]);
                points.push([bucket_time, hi]);
                in_bucket = 0;
            }
        }
        if in_bucket > 0 {
            points.push([bucket_time, lo]);
            points.push([bucket_time, hi]);
        }

        if let (Some(last), Some(point)) = (self.samples.back(), points.last())
            && last[1] != point[1]
        {
            points.push(*last);
        }
        points
    }

    // -- Layout blocks ------------------------------------------------------

    fn plot_card(&mut self, ui: &mut Ui, peak: Option<f32>) {
        raised_card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::section_label(ui, "INPUT WAVEFORM");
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
            let range = self.display_range(peak);
            let points = self.plot_points(x0);
            let playhead = self.playhead;
            let show_targets = self.show_targets;
            let area_fill = self.area_fill;
            let latest = self.samples.back().copied();
            let unit = self.time_unit;

            Plot::new("input_waveform_plot")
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
                .x_axis_label(unit.axis_label())
                .x_axis_formatter(move |mark, _| format_time_mark(mark.value, mark.step_size, unit))
                .coordinates_formatter(
                    Corner::LeftBottom,
                    CoordinatesFormatter::new(move |point, _| {
                        format!(
                            "t: {}\ny: {:+.3}",
                            format_time_value(point.x, unit),
                            point.y
                        )
                    }),
                )
                .y_axis_label("AMPLITUDE")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([x0, -range], [x1, range]));

                    if show_targets {
                        for value in [-1.0_f64, -0.5, 0.5, 1.0] {
                            let (color, style) = if value.abs() > 0.5 {
                                (alpha(MUTED, 55), LineStyle::dotted_dense())
                            } else {
                                (alpha(MUTED, 85), LineStyle::dashed_dense())
                            };
                            plot_ui.hline(
                                HLine::new(format!("reference {value}"), value)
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

                    if points.len() >= 2 {
                        let mut line = Line::new("waveform", PlotPoints::new(points))
                            .color(ACCENT)
                            .width(1.5);
                        if area_fill {
                            line = line.fill(0.0).fill_alpha(0.08);
                        }
                        plot_ui.line(line);
                    }

                    if let Some(last) = latest {
                        plot_ui
                            .points(Points::new("current", vec![last]).color(ACCENT).radius(4.0));
                    }
                });
        });
    }

    fn stats_row(&self, ui: &mut Ui, peak: Option<f32>, rms: Option<f32>) {
        let current = self.current();

        let gap = 14.0;
        let tile_width = (ui.available_width() - gap * 2.0) / 3.0;

        let current_value = current
            .map(|v| format!("{v:+.3}"))
            .unwrap_or_else(|| "—".to_owned());
        let current_caption = current
            .map(|v| format!("{:+.1}% full scale", v * 100.0))
            .unwrap_or_else(|| "waiting for input".to_owned());

        let peak_value = peak
            .map(|v| format!("{v:.3}"))
            .unwrap_or_else(|| "—".to_owned());
        let peak_caption = format!(
            "peak over {} window",
            format_duration(self.window as f64, self.time_unit)
        );

        let (rms_value, rms_unit, rms_caption) = match rms {
            Some(v) if v > 0.0 => (
                format!("{:.1}", 20.0 * v.log10()),
                "DBFS",
                format!(
                    "RMS over {} window",
                    format_duration(self.window as f64, self.time_unit)
                ),
            ),
            _ => ("—".to_owned(), "", "no signal".to_owned()),
        };

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            widgets::stat_tile(
                ui,
                tile_width,
                "CURRENT LEVEL",
                &current_value,
                "",
                &current_caption,
                ACCENT,
            );
            widgets::stat_tile(
                ui,
                tile_width,
                "PEAK LEVEL",
                &peak_value,
                "",
                &peak_caption,
                AMBER,
            );
            widgets::stat_tile(
                ui,
                tile_width,
                "RMS LEVEL",
                &rms_value,
                rms_unit,
                &rms_caption,
                VIOLET,
            );
        });
    }

    fn transport_card(&mut self, ui: &mut Ui, requested_rate: &mut u32) {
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
                    let mode = match self.input_mode {
                        AudioMode::Mono => "MONO INPUT",
                        AudioMode::Stereo => "STEREO INPUT",
                    };
                    ui.label(RichText::new(mode).size(8.5).color(MUTED));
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
            widgets::kv_row(
                ui,
                "History",
                &format_duration(self.history_secs(), self.time_unit),
                MUTED,
            );
            widgets::kv_row(
                ui,
                "Window",
                &format_duration(self.window as f64, self.time_unit),
                MUTED,
            );
            widgets::kv_row(ui, "Source", "live input", GREEN);
            sample_rate_control(ui, requested_rate, &mut self.auto_sample_rate);
            ui.add_space(2.0);
            ui.label(
                RichText::new(
                    "Live audio from the default input device. Pitch analysis is not wired up yet, so the plot shows the raw waveform.",
                )
                .size(10.0)
                .color(FAINT),
            );
        });
    }

    fn display_card(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::section_label(ui, "DISPLAY");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    unit_selector(ui, &mut self.time_unit);
                });
            });
            ui.add_space(4.0);

            slider_header(
                ui,
                "Time window",
                &format_duration(self.window as f64, self.time_unit),
            );
            ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(100.0);
            ui.add(
                egui::Slider::new(&mut self.window, 0.001..=12.0)
                    .show_value(false)
                    .logarithmic(true)
                    .trailing_fill(true),
            );
            ui.horizontal(|ui| {
                ui.label(RichText::new("1 ms").size(8.5).color(FAINT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("12 s").size(8.5).color(FAINT));
                });
            });

            ui.add_space(4.0);
            widgets::switch_row(ui, &mut self.auto_range, "Auto scale", "");
            let range_text = if self.auto_range {
                "auto".to_owned()
            } else {
                format!("± {:.2}", self.range)
            };
            slider_header(ui, "Amplitude range", &range_text);
            ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(100.0);
            ui.add_enabled(
                !self.auto_range,
                egui::Slider::new(&mut self.range, 0.05..=2.0)
                    .show_value(false)
                    .step_by(0.05)
                    .trailing_fill(true),
            );

            ui.add_space(6.0);
            widgets::switch_row(ui, &mut self.show_targets, "Reference lines", "");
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
        "AMPLITUDE",
        FontId::proportional(8.5),
        FAINT,
    );
}

fn unit_selector(ui: &mut Ui, unit: &mut TimeUnit) {
    if ui
        .selectable_label(
            *unit == TimeUnit::Milliseconds,
            RichText::new("ms").size(11.0),
        )
        .clicked()
    {
        *unit = TimeUnit::Milliseconds;
    }
    if ui
        .selectable_label(*unit == TimeUnit::Seconds, RichText::new("s").size(11.0))
        .clicked()
    {
        *unit = TimeUnit::Seconds;
    }
}

fn sample_rate_control(ui: &mut Ui, requested: &mut u32, auto: &mut bool) {
    let mut index = audio::SAMPLE_RATES
        .iter()
        .position(|&rate| rate == *requested)
        .unwrap_or_else(|| {
            audio::SAMPLE_RATES
                .iter()
                .position(|&rate| rate == audio::DEFAULT_SAMPLE_RATE)
                .unwrap_or(0)
        });

    ui.horizontal(|ui| {
        ui.label(RichText::new("Sample rate").size(10.5).color(FAINT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format_rate(*requested))
                    .size(10.5)
                    .color(TEXT)
                    .monospace(),
            );
            if ui
                .checkbox(auto, RichText::new("Auto").size(10.0))
                .changed()
                && *auto
            {
                *requested = audio::DEFAULT_SAMPLE_RATE;
                index = audio::SAMPLE_RATES
                    .iter()
                    .position(|&rate| rate == *requested)
                    .unwrap_or(index);
            }
        });
    });

    ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(100.0);
    let response = ui.add_enabled(
        !*auto,
        egui::Slider::new(&mut index, 0..=audio::SAMPLE_RATES.len() - 1)
            .show_value(false)
            .step_by(1.0)
            .trailing_fill(true),
    );
    if response.changed() {
        *requested = audio::SAMPLE_RATES[index];
    }

    ui.horizontal(|ui| {
        ui.label(RichText::new("8 kHz").size(8.5).color(FAINT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new("96 kHz").size(8.5).color(FAINT));
        });
    });
}

fn format_rate(rate: u32) -> String {
    let mut value = format!("{:.3}", rate as f64 / 1000.0);
    while value.ends_with('0') {
        value.pop();
    }
    if value.ends_with('.') {
        value.pop();
    }
    format!("{value} kHz")
}

fn format_duration(seconds: f64, unit: TimeUnit) -> String {
    match unit {
        TimeUnit::Seconds => {
            let decimals = if seconds >= 1.0 {
                2
            } else if seconds >= 0.01 {
                3
            } else {
                4
            };
            format!("{seconds:.decimals$} s")
        }
        TimeUnit::Milliseconds => {
            let millis = seconds * 1000.0;
            let decimals = if millis >= 10.0 { 1 } else { 2 };
            format!("{millis:.decimals$} ms")
        }
    }
}

fn format_time_mark(value: f64, step: f64, unit: TimeUnit) -> String {
    let value = value * unit.factor();
    let step = step * unit.factor();
    let decimals = if step > 0.0 {
        (-step.log10()).round().clamp(0.0, 6.0) as usize
    } else {
        0
    };
    format!("{value:.decimals$}")
}

fn format_time_value(seconds: f64, unit: TimeUnit) -> String {
    match unit {
        TimeUnit::Seconds => format!("{seconds:.4} s"),
        TimeUnit::Milliseconds => format!("{:.3} ms", seconds * 1000.0),
    }
}

fn slider_header(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(11.0).color(TEXT).monospace());
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = audio::DEFAULT_SAMPLE_RATE as f64;

    fn info_with(values: &[f32]) -> Box<RecordedAudioInfo> {
        let values = values.to_vec();
        // The 3 s sample array overflows a debug test thread's small stack.
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let mut info = Box::new(RecordedAudioInfo::default());
                for value in values {
                    info.data.append(value);
                }
                info
            })
            .expect("spawn construction thread")
            .join()
            .expect("construct RecordedAudioInfo")
    }

    #[test]
    fn ingest_timestamps_samples_with_the_audio_clock() {
        let info = info_with(&[0.25, -0.5, 1.0]);
        let mut screen = CurveScreen::default();
        screen.ingest(&info);

        assert_eq!(screen.samples.len(), 3);
        assert_eq!(screen.samples[0], [0.0, 0.25]);
        assert_eq!(screen.samples[1], [1.0 / RATE, -0.5]);
        assert_eq!(screen.samples[2], [2.0 / RATE, 1.0]);
        assert_eq!(screen.playhead, 2.0 / RATE);
    }

    #[test]
    fn ingest_only_pulls_samples_new_since_last_frame() {
        let mut info = info_with(&[0.1, 0.2]);
        let mut screen = CurveScreen::default();
        screen.ingest(&info);

        info.data.append(0.3);
        screen.ingest(&info);

        assert_eq!(screen.samples.len(), 3);
        assert_eq!(screen.samples[2], [2.0 / RATE, 0.3f32 as f64]);
        assert_eq!(screen.next_index, 3);
    }

    #[test]
    fn paused_screen_resumes_without_losing_history() {
        let mut info = info_with(&[0.1]);
        let mut screen = CurveScreen {
            running: false,
            ..Default::default()
        };

        info.data.append(0.2);
        screen.ingest(&info);
        assert!(screen.samples.is_empty());

        screen.running = true;
        screen.ingest(&info);
        assert_eq!(screen.samples.len(), 2);
    }

    #[test]
    fn clear_restarts_the_time_axis() {
        let mut info = info_with(&[0.1, 0.2]);
        let mut screen = CurveScreen::default();
        screen.ingest(&info);
        screen.clear();

        info.data.append(0.3);
        screen.ingest(&info);

        assert_eq!(screen.samples.len(), 1);
        assert_eq!(screen.samples[0], [0.0, 0.3f32 as f64]);
        assert_eq!(screen.playhead, 0.0);
    }

    #[test]
    fn time_units_format_labels() {
        assert_eq!(format_duration(8.0, TimeUnit::Seconds), "8.00 s");
        assert_eq!(format_duration(0.010, TimeUnit::Milliseconds), "10.0 ms");
        assert_eq!(format_duration(0.001, TimeUnit::Milliseconds), "1.00 ms");

        assert_eq!(format_time_mark(0.008, 0.001, TimeUnit::Seconds), "0.008");
        assert_eq!(format_time_mark(0.008, 0.001, TimeUnit::Milliseconds), "8");
        assert_eq!(
            format_time_mark(0.0005, 0.0001, TimeUnit::Milliseconds),
            "0.5"
        );
    }

    #[test]
    fn sample_rate_options_are_sorted_and_include_default() {
        assert!(audio::SAMPLE_RATES.is_sorted());
        assert!(audio::SAMPLE_RATES.contains(&audio::DEFAULT_SAMPLE_RATE));
        assert!(audio::SAMPLE_RATES[0] < audio::DEFAULT_SAMPLE_RATE);
    }

    #[test]
    fn sample_rates_format_as_khz() {
        assert_eq!(format_rate(44_100), "44.1 kHz");
        assert_eq!(format_rate(48_000), "48 kHz");
        assert_eq!(format_rate(22_050), "22.05 kHz");
        assert_eq!(format_rate(11_025), "11.025 kHz");
    }

    #[test]
    fn auto_range_adds_headroom_above_the_peak() {
        let screen = CurveScreen::default();
        assert_eq!(screen.display_range(None), 0.05);
        assert_eq!(screen.display_range(Some(1.6)), 1.6f32 as f64 * 1.2);
    }

    #[test]
    fn manual_range_is_used_when_auto_scale_is_off() {
        let screen = CurveScreen {
            auto_range: false,
            range: 0.5,
            ..Default::default()
        };
        assert_eq!(screen.display_range(Some(1.6)), 0.5);
    }

    #[test]
    fn time_is_absolute_when_the_ring_wraps() {
        let mut info = info_with(&[]);
        let mut screen = CurveScreen::default();
        let chunk = audio::MAX_SAMPLES / 4;

        for _ in 0..5 {
            for _ in 0..chunk {
                info.data.append(0.0);
            }
            screen.ingest(&info);
        }

        let expected = 5 * chunk as u64;
        assert_eq!(screen.next_index, expected);
        assert_eq!(screen.samples.len() as u64, expected);
        assert_eq!(info.data.retained(), audio::MAX_SAMPLES);
        assert_eq!(
            screen.samples.back().unwrap()[0],
            (expected - 1) as f64 / RATE
        );
    }

    #[test]
    fn rate_change_restarts_the_time_axis() {
        let mut info = info_with(&[0.1, 0.2]);
        let mut screen = CurveScreen::default();
        screen.ingest(&info);

        info.sample_rate = 48_000;
        info.stream_start = info.data.written();
        info.data.append(0.3);
        screen.ingest(&info);

        assert_eq!(screen.active_rate, 48_000);
        assert_eq!(screen.samples.len(), 1);
        assert_eq!(screen.samples[0], [0.0, 0.3f32 as f64]);
        assert_eq!(screen.next_index, 3);
    }

    #[test]
    fn overrun_keeps_history_and_resyncs_to_the_ring() {
        let mut info = info_with(&[0.1]);
        let mut screen = CurveScreen::default();
        screen.ingest(&info);

        // Append more than the ring can hold before the next ingest.
        for _ in 0..200_000 {
            info.data.append(0.5);
        }
        screen.ingest(&info);

        assert_eq!(screen.next_index, info.data.written());
        assert_eq!(screen.samples.len(), 1 + info.data.retained());
        assert_eq!(screen.samples[1][0], info.data.first_index() as f64 / RATE);
    }
}
