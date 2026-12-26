// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{Palette, RangeManagerAction};
use serde::{Serialize, de::DeserializeOwned};

use crate::mixture_maker::MixtureMakerAction;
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

        if let MixtureMakerAction::TargetChanged(target) = self.mixture_maker.show(ui) {
            self.range_manager.set_target_colour(target.as_ref());
        }

        if self.manager_open {
            let open = self.manager_open;
            ui.ctx().show_viewport_immediate(
                egui::ViewportId::from_hash_of("paint_range_manager"),
                egui::ViewportBuilder::default()
                    .with_title("Paint Range Manager")
                    .with_inner_size([960.0, 520.0]),
                |ui, _class| {
                    let mgr_act = self.range_manager.show(ui);
                    match mgr_act {
                        RangeManagerAction::AddToPalette(rp) => {
                            self.mixture_maker.add_paint(&rp);
                        }
                        RangeManagerAction::SetAsTarget(rp) => {
                            let rgb = rp.colour();
                            self.mixture_maker.target_rgb = Some(rgb);
                            self.mixture_maker
                                .mixed_colour_display
                                .set_target_colour(Some(&rgb));
                            self.mixture_maker
                                .attributes_display
                                .set_target_colour(Some(&rgb));
                            self.range_manager.set_target_colour(Some(&rgb));
                        }
                        other => action = other,
                    }
                },
            );
            self.manager_open = open;
        }

        action
    }
}
