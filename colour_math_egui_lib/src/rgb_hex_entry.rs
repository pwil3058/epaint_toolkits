// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::RGB;
use colour_math_beigui::RGBHexEntry;

use crate::hex_entry::*;

pub trait ShowRGBHexEntry {
    fn show(&self, ui: &mut egui::Ui) -> Option<RGB<u8>>;
}

impl ShowRGBHexEntry for RGBHexEntry {
    fn show(&self, ui: &mut egui::Ui) -> Option<RGB<u8>> {
        let mut changed = false;
        ui.horizontal(|ui| {
            for entry in self.entries.iter() {
                changed |= entry.show(ui).is_some()
            }
        });
        if changed { Some(self.rgb()) } else { None }
    }
}
