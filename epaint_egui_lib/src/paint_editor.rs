// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_egui_lib::ShowColourMath;

use epaint::paint_medium::PaintMedium;
use epaint_beigui::{
    EditorIndicator, MaskedCondns, MediumEditor, PaintEditor, SAV_ID_CHANGED, SAV_ID_READY,
    SAV_NAME_CHANGED, SAV_NAME_READY, SAV_NOTES_CHANGED, SAV_RGB_CHANGED,
};

use crate::ShowEpaint;

impl<M> ShowEpaint for PaintEditor<M>
where
    M: PaintMedium,
    MediumEditor<M>: ShowEpaint<Output = u64>,
{
    type Output = ();

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        ui.vertical(|ui| {
            if self.id_entry.show(ui) {
                let condns = SAV_ID_CHANGED
                    | if self.id_entry.is_ready() {
                        SAV_ID_READY
                    } else {
                        0
                    };
                self.current_state.merge(MaskedCondns {
                    condns,
                    mask: SAV_ID_READY | SAV_ID_CHANGED,
                });
            }

            if self.name_entry.show(ui) {
                let condns = SAV_NAME_CHANGED
                    | if self.name_entry.is_ready() {
                        SAV_NAME_READY
                    } else {
                        0
                    };
                self.current_state.merge(MaskedCondns {
                    condns,
                    mask: SAV_NAME_READY | SAV_NAME_CHANGED,
                });
            }

            if self.notes_entry.show(ui) {
                self.current_state.merge(MaskedCondns {
                    condns: SAV_NOTES_CHANGED,
                    mask: SAV_NOTES_CHANGED,
                });
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            let prop_flags = self.medium_editor.show(ui);
            if prop_flags != 0 {
                self.current_state.merge(MaskedCondns {
                    condns: prop_flags,
                    mask: prop_flags,
                });
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            if self.colour_editor.show(ui) {
                self.current_state.merge(MaskedCondns {
                    condns: SAV_RGB_CHANGED,
                    mask: SAV_RGB_CHANGED,
                });
            }
            ui.add_space(6.0);

            let bar_width = f32::from(self.width);
            let bar_height = 6.0;

            let (bar_color, bar_tip) = match self.indicator() {
                EditorIndicator::Idle => (
                    egui::Color32::BLACK,
                    "Idle: no paint loaded and no unsaved changes",
                ),
                EditorIndicator::ReadyWithChanges => (
                    egui::Color32::from_rgb(0xF1, 0xC4, 0x0F),
                    "Ready: unsaved changes can be added/saved",
                ),
                EditorIndicator::IncompleteWithChanges => (
                    egui::Color32::from_rgb(0xE7, 0x4C, 0x3C),
                    "Incomplete: ID and Name are required before saving",
                ),
                EditorIndicator::CleanEditing => (
                    egui::Color32::from_rgb(0x2E, 0xCC, 0x71),
                    "Editing: paint loaded with no unsaved changes",
                ),
            };

            let (bar_rect, bar_resp) =
                ui.allocate_exact_size(egui::vec2(bar_width, bar_height), egui::Sense::hover());
            ui.painter().rect_filled(bar_rect, 2.0, bar_color);
            bar_resp.on_hover_text(bar_tip);

            ui.add_space(3.0);
        });
    }
}
