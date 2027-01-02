// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use colour_math_egui_lib::hue_wheel::ShowHueWheelWithMenu;

use epaint_beigui::{ColouredItemType, IntoColouredItemType, MixtureHueWheel, MixtureWheelAction};

use crate::ShowEpaint;

impl ShowEpaint for MixtureHueWheel {
    type Output = MixtureWheelAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        self.wheel
            .show_with_menu(ui, |cs| {
                let key = cs.key().to_owned();
                match cs.shape().into_coloured_item_type() {
                    ColouredItemType::Mixture => Some(vec![
                        ("Edit", MixtureWheelAction::EditMixture(key.clone())),
                        ("Inspect", MixtureWheelAction::InspectMixture(key.clone())),
                        ("Remove", MixtureWheelAction::RemoveMixture(key)),
                    ]),
                    ColouredItemType::Paint => Some(vec![
                        ("Inspect", MixtureWheelAction::InspectPaint(key.clone())),
                        ("Remove from Palette", MixtureWheelAction::RemovePaint(key)),
                    ]),
                    _ => None,
                }
            })
            .unwrap_or(MixtureWheelAction::None)
    }
}
