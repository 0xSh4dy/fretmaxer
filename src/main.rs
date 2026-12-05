mod audio;
mod config;
mod screens;
mod theme;
mod utils;
mod widgets;

use std::sync::{Arc, Mutex};

use config::CurrentMode;
use eframe::egui::{self, Align, Layout, Margin, Sense};

struct Fretmaxer {
    mode: CurrentMode,
    tuner: screens::tuner::TunerScreen,
    curve: screens::curve::CurveScreen,
    capture: Option<cpal::Stream>,
    audio_buffer: Arc<Mutex<audio::RecordedAudioInfo>>,
    sample_rate: u32,
}

impl Default for Fretmaxer {
    fn default() -> Self {
        Self {
            mode: CurrentMode::default(),
            tuner: Default::default(),
            curve: Default::default(),
            capture: None,
            audio_buffer: Default::default(),
            sample_rate: audio::DEFAULT_SAMPLE_RATE,
        }
    }
}

impl Fretmaxer {
    fn apply_mode(&mut self) {
        match self.mode {
            CurrentMode::BendVibratoCurve => {
                if self.capture.is_none() {
                    self.start_capture();
                }
            }
            CurrentMode::Tuner => {
                self.capture = None;
                if let Ok(info) = self.audio_buffer.lock() {
                    println!("{info}");
                }
            }
        }
    }

    fn start_capture(&mut self) {
        match audio::record_audio(Arc::clone(&self.audio_buffer), self.sample_rate) {
            Ok(stream) => self.capture = Some(stream),
            Err(err) => {
                eprintln!(
                    "fretmaxer: could not start audio capture at {} Hz: {err}",
                    self.sample_rate
                );
                let fallback = audio::default_sample_rate();
                if self.sample_rate != fallback {
                    self.sample_rate = fallback;
                    match audio::record_audio(Arc::clone(&self.audio_buffer), self.sample_rate) {
                        Ok(stream) => self.capture = Some(stream),
                        Err(err) => eprintln!("fretmaxer: could not start audio capture: {err}"),
                    }
                }
            }
        }
    }

    fn apply_sample_rate(&mut self) {
        let requested = self.sample_rate;
        let previous = self
            .audio_buffer
            .lock()
            .map(|info| info.sample_rate)
            .unwrap_or(audio::DEFAULT_SAMPLE_RATE);
        if requested == previous {
            return;
        }

        self.capture = None;
        match audio::record_audio(Arc::clone(&self.audio_buffer), requested) {
            Ok(stream) => self.capture = Some(stream),
            Err(err) => {
                eprintln!("fretmaxer: could not switch sample rate to {requested} Hz: {err}");
                self.sample_rate = previous;
                match audio::record_audio(Arc::clone(&self.audio_buffer), previous) {
                    Ok(stream) => self.capture = Some(stream),
                    Err(err) => eprintln!("fretmaxer: could not restart audio capture: {err}"),
                }
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 78.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add_space(28.0);
                widgets::brand(ui);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(28.0);
                    widgets::mode_switch(ui, &mut self.mode);
                });
            },
        );
    }
}

impl eframe::App for Fretmaxer {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::paint_background(ui);

        ui.spacing_mut().item_spacing.y = 0.0;
        let previous_mode = self.mode;
        self.top_bar(ui);
        if self.mode != previous_mode {
            self.apply_mode();
        }

        let (divider, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(divider, 0, theme::BORDER);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(Margin {
                        left: 28,
                        right: 28,
                        top: 24,
                        bottom: 28,
                    })
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        match self.mode {
                            CurrentMode::Tuner => self.tuner.ui(ui),
                            CurrentMode::BendVibratoCurve => {
                                if let Ok(info) = self.audio_buffer.lock() {
                                    self.curve.ingest(&info);
                                }
                                self.curve.ui(ui, &mut self.sample_rate);
                            }
                        }
                    });
            });

        if self.mode == CurrentMode::BendVibratoCurve && !ui.ctx().input(|i| i.pointer.any_down()) {
            self.apply_sample_rate();
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::BG_BOTTOM.to_normalized_gamma_f32()
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Fretmaxer")
            .with_app_id("fretmaxer")
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([980.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Fretmaxer",
        options,
        Box::new(|cc| {
            theme::configure(&cc.egui_ctx);
            Ok(Box::new(Fretmaxer::default()))
        }),
    )
}
