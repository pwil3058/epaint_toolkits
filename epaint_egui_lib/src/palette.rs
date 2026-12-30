// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;
use epaint_beigui::MixtureMakerAction;
use epaint_beigui::{Palette, RangeManagerAction};
use serde::{Serialize, de::DeserializeOwned};

use crate::{IconSet, ShowEpaint};

impl<M: PaintMedium> ShowEpaint for Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    type Output = RangeManagerAction<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = RangeManagerAction::None;

        ui.horizontal(|ui| {
            let icons = IconSet::from_ctx(ui.ctx());
            if icons
                .button(
                    ui,
                    "Open / close Paint Range Manager",
                    "series_paint_load",
                    20.0,
                )
                .clicked()
            {
                self.manager_open = !self.manager_open;
            }
            ui.label("Paint Ranges");
        });

        ui.separator();

        ui.horizontal_top(|ui| {
            self.hue_wheel.show(ui);
            ui.separator();
            match self.mixture_maker.show(ui) {
                MixtureMakerAction::TargetChanged(target) => {
                    self.set_target_colour(target.as_ref());
                }
                MixtureMakerAction::PaintRemoved(rp) => {
                    self.remove_paint(rp.key());
                }
                MixtureMakerAction::MixtureCommitted(_mix) => {}
                MixtureMakerAction::None => {}
            }
        });

        if self.manager_open {
            let viewport_id = egui::ViewportId::from_hash_of("paint_range_manager_viewport");
            let builder = egui::ViewportBuilder::default()
                .with_title("Paint Range Manager")
                .with_inner_size([960.0, 520.0]);

            ui.ctx()
                .show_viewport_immediate(viewport_id, builder, |ui, _class| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        self.manager_open = false;
                    }
                    match self.range_manager.show(ui) {
                        RangeManagerAction::AddToPalette(rp) => {
                            self.add_paint(&rp);
                        }
                        other => action = other,
                    }
                });
        }

        action
    }
}
