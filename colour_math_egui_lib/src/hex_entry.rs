// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::HexEntry;
use eframe::egui;

use crate::ColourMathInto;

pub trait ShowHexEntry {
    fn show(&self, ui: &mut egui::Ui, initial_value: Option<u8>) -> Option<u8>;
}

impl ShowHexEntry for HexEntry<u8> {
    fn show(&self, ui: &mut egui::Ui, initial_value: Option<u8>) -> Option<u8> {
        let initial_value = if let Some(initial_value) = initial_value {
            self.set_value(initial_value);
            initial_value
        } else {
            self.value()
        };

        let base_id = ui.scope_id().with(std::ptr::from_ref(self));
        let buffer_key = base_id.with("hex_buffer");

        ui.horizontal(move |ui| {
            let mut buffer = ui
                .ctx()
                .data_mut(|d| d.get_temp_mut_or_default::<String>(buffer_key).clone());

            if let Some(coloured_label) = self.label {
                let (label, colour) = coloured_label.cm_into();
                ui.colored_label(colour, label);
            }

            let edit = egui::TextEdit::singleline(&mut buffer)
                .id(base_id.with("field"))
                .desired_width(48.0)
                .font(egui::FontId::monospace(14.0));
            let response = ui.add(edit);

            if !response.has_focus() {
                let formatted = format!("0x{:02X}", self.value());
                if buffer != formatted {
                    buffer = formatted;
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(buffer_key, buffer.clone()));
                }
            } else if response.changed() {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(buffer_key, buffer.clone()));
            }

            if response.has_focus() {
                if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                    if let Some(value) = self.incr_value() {
                        buffer = format!("0x{:02X}", value);
                        ui.ctx()
                            .data_mut(|d| d.insert_temp(buffer_key, buffer.clone()));
                    } else {
                        print!("\x07");
                    }
                }
                if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                    if let Some(value) = self.decr_value() {
                        buffer = format!("0x{:02X}", value);
                        ui.ctx()
                            .data_mut(|d| d.insert_temp(buffer_key, buffer.clone()));
                    } else {
                        print!("\x07");
                    }
                }
            }

            if response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let trimmed = buffer.trim_start_matches("0x").trim_start_matches("0X");
                if let Ok(Some(value)) = self.set_value_from_text(trimmed) {
                    buffer = format!("0x{:02X}", value);
                }
                ui.ctx()
                    .data_mut(|d| d.insert_temp(buffer_key, buffer.clone()));
            }
        });

        let new_value = self.value();
        if new_value == initial_value {
            None
        } else {
            Some(new_value)
        }
    }
}
