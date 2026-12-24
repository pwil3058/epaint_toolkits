// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_egui_lib::ShowColourMath;
use eframe::egui;
use epaint_beigui::{PaintHueWheel, PaintWheelAction};

use crate::ShowEpaint;

impl ShowEpaint for PaintHueWheel {
    type Output = PaintWheelAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        // Delegate to self.wheel.show(ui) and map its popup action to PaintWheelAction
        // (matching your existing impl in paint_factory.rs)
        self.wheel.show(ui);
        PaintWheelAction::None
    }
}
