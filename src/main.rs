mod config;
mod screens;
mod theme;
mod widgets;

use config::CurrentMode;
use eframe::egui::{self, Align, Layout, Margin, Sense};

#[derive(Default)]
struct Audiomon {
    mode: CurrentMode,
    tuner: screens::tuner::TunerScreen,
    curve: screens::curve::CurveScreen,
}

impl Audiomon {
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

impl eframe::App for Audiomon {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::paint_background(ui);

        ui.spacing_mut().item_spacing.y = 0.0;
        self.top_bar(ui);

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
                            CurrentMode::BendVibratoCurve => self.curve.ui(ui),
                        }
                    });
            });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::BG_BOTTOM.to_normalized_gamma_f32()
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Audiomon")
            .with_app_id("audiomon")
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([980.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Audiomon",
        options,
        Box::new(|cc| {
            theme::configure(&cc.egui_ctx);
            Ok(Box::new(Audiomon::default()))
        }),
    )
}
