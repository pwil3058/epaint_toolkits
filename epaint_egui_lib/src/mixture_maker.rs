// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use colour_math::RGB;
use colour_math_egui_lib::ShowColourMath;

use epaint::{PaintMedium, new_paint::RangePaint};
use epaint_beigui::MixtureMaker;

use crate::{ShowEpaint, mix_components::MixComponentsAction};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixtureMakerAction<M: PaintMedium> {
    None,
    TargetChanged(Option<RGB<u8>>),
    PaintRemoved(RangePaint<M>),
}

impl<M: PaintMedium> ShowEpaint for MixtureMaker<M> {
    type Output = MixtureMakerAction<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = MixtureMakerAction::None;
        let width = f32::from(self.mixed_colour_display.size.width)
            .max(f32::from(self.name_entry.min_width))
            .max(340.0);

        ui.vertical(|ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.y = 6.0;

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Mix ID:").strong());
                ui.label(egui::RichText::new(&self.current_mix_id).monospace());
            });

            self.name_entry.show(ui);
            self.notes_entry.show(ui);

            self.attributes_display.show(ui);
            self.mixed_colour_display.show(ui);

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.mixed_colour_display.has_samples(),
                        egui::Button::new("Set Target from Samples"),
                    )
                    .on_hover_text("Use average of sampled pixels as target colour")
                    .clicked()
                    && let Some(avg) = self.mixed_colour_display.average_sample_rgb()
                {
                    self.target_rgb = Some(avg);
                    self.mixed_colour_display.set_target_colour(Some(&avg));
                    self.attributes_display.set_target_colour(Some(&avg));
                    action = MixtureMakerAction::TargetChanged(Some(avg));
                }

                if ui
                    .add_enabled(self.target_rgb.is_some(), egui::Button::new("Clear Target"))
                    .clicked()
                {
                    self.target_rgb = None;
                    self.mixed_colour_display
                        .set_target_colour(Option::<&RGB<u8>>::None);
                    self.attributes_display
                        .set_target_colour(Option::<&RGB<u8>>::None);
                    action = MixtureMakerAction::TargetChanged(None);
                }

                if ui.button("Take Sample").clicked() {
                    self.mixed_colour_display.screen_sampler.start_selection();
                }
            });

            ui.add_space(4.0);
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Palette Paints:").strong());
                if !self.mix_components.mix_components.is_empty()
                    && ui.small_button("Zero Parts").clicked()
                {
                    self.mix_components.zero_all_parts();
                    self.update_colour();
                }
            });

            match self.mix_components.show(ui) {
                MixComponentsAction::Changed => {
                    self.update_colour();
                }
                MixComponentsAction::Removed(rp) => {
                    self.update_colour();
                    action = MixtureMakerAction::PaintRemoved(rp);
                }
                MixComponentsAction::None => {}
            }
        });

        action
    }
}
