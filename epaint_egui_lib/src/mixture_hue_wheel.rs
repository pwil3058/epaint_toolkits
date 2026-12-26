// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_egui_lib::ShowColourMath;
use eframe::egui;
use epaint_beigui::{MixtureHueWheel, MixtureWheelAction};

use crate::ShowEpaint;

impl ShowEpaint for MixtureHueWheel {
    type Output = MixtureWheelAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        self.wheel.show(ui);
        MixtureWheelAction::None
    }
}
