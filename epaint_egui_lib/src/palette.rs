// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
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

        if self.manager_open {
            let mut open = self.manager_open;
            egui::Window::new("Paint Range Manager")
                .open(&mut open)
                .resizable(true)
                .default_size(egui::vec2(960.0, 520.0))
                .show(ui.ctx(), |ui| {
                    action = self.range_manager.show(ui);
                });
            self.manager_open = open;
        }

        action
    }
}
