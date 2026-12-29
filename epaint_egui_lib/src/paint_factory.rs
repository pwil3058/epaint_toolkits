// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use serde::{Serialize, de::DeserializeOwned};

use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{FactoryAction, FactoryTab, PaintFactory, PaintTableAction, PendingConfirm};

use crate::ShowEpaint;
use crate::icons::IconSet;

impl<M: PaintMedium> ShowEpaint for PaintFactory<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
    epaint_beigui::MediumEditor<M>: ShowEpaint<Output = u64>,
{
    type Output = FactoryAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        self.sync_button_states();
        let mut action = FactoryAction::None;
        let icons = IconSet::from_ctx(ui.ctx());

        // 1. Top Menu / Tool Bar
        egui::Panel::top("paint_factory_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(op) = self.toolbar.show(ui) {
                    action = self.apply_toolbar_op(op);
                }

                ui.separator();

                let path_text = self
                    .current_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "<Unsaved Collection>".to_string());
                ui.label(egui::RichText::new(path_text).monospace());

                // Far-right large traffic-light save status icon
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (icon_name, tip) = self.save_status_icon();
                    if let Some(resp) = icons.image(ui, icon_name, 28.0) {
                        resp.on_hover_text(tip);
                    }
                });
            });
        });

        // 2. Right Panel: PaintEditor
        egui::Panel::right("paint_factory_editor_panel")
            .resizable(false)
            .show(ui, |ui| {
                self.paint_editor.show(ui);

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    if let Some(op) = self.editor_buttons.show(ui) {
                        self.apply_editor_op(op);
                    }
                });

                ui.add_space(4.0);
                ui.label(&self.status_message);
            });

        // 3. Central Panel: Series Metadata + Notebook (Paint List / Hue Wheel)
        egui::CentralPanel::default().show(ui, |ui| {
            let name_changed = self.series_name_entry.show(ui);
            let prop_changed = self.proprietor_entry.show(ui);
            if name_changed || prop_changed {
                self.sync_range_id_from_entries();
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.active_tab, FactoryTab::PaintList, "Paint List");
                ui.selectable_value(
                    &mut self.active_tab,
                    FactoryTab::HueWheel,
                    "Hue/Attribute Wheel",
                );
            });
            ui.separator();

            match self.active_tab {
                FactoryTab::PaintList => match self.paint_table.show(ui) {
                    PaintTableAction::Selected(key) => {
                        self.hue_wheel.selected_key = Some(key);
                    }
                    PaintTableAction::Activated(key) => {
                        self.perform_edit_paint(&key);
                    }
                    PaintTableAction::Action(op, key) => {
                        self.apply_menu_action(op, &key);
                    }
                    PaintTableAction::None => {}
                },
                FactoryTab::HueWheel => {
                    let side_dimension = ui
                        .available_width()
                        .min(ui.available_height() - 32.0)
                        .max(200.0);
                    self.hue_wheel
                        .wheel
                        .set_side_dimension(side_dimension.into());
                    match self.hue_wheel.show(ui) {
                        epaint_beigui::PaintWheelAction::Selected(key) => {
                            self.paint_table.selected_key = Some(key);
                        }
                        epaint_beigui::PaintWheelAction::Activated(key) => {
                            self.request_edit_paint(&key);
                        }
                        epaint_beigui::PaintWheelAction::Action(op, key) => {
                            self.apply_menu_action(op, &key);
                        }
                        epaint_beigui::PaintWheelAction::None => {}
                    }
                }
            }
        });

        // 4. Confirmation Dialog Modal
        if let Some(confirm) = self.pending_confirm.clone() {
            let mut open = true;
            egui::Window::new("Confirm Action")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut open)
                .show(ui.ctx(), |ui| {
                    match &confirm {
                        PendingConfirm::RemovePaint(key) => {
                            ui.label(format!("Confirm remove '{key}'?"));
                        }
                        PendingConfirm::EditDiscardingChanges(key) => {
                            ui.label(format!(
                                "Current paint has unsaved changes! Discard them and edit '{key}'?"
                            ));
                        }
                        PendingConfirm::ResetDiscardingRange => {
                            ui.label("Collection has unsaved changes! Discard them and reset?");
                        }
                        PendingConfirm::LoadDiscardingRange => {
                            ui.label("Collection has unsaved changes! Discard them and load?");
                        }
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.pending_confirm = None;
                        }
                        if ui.button("Continue").clicked() {
                            self.pending_confirm = None;
                            match confirm {
                                PendingConfirm::RemovePaint(key) => {
                                    self.perform_remove_paint(&key);
                                }
                                PendingConfirm::EditDiscardingChanges(key) => {
                                    self.perform_edit_paint(&key);
                                }
                                PendingConfirm::ResetDiscardingRange => {
                                    self.unguarded_reset();
                                }
                                PendingConfirm::LoadDiscardingRange => {
                                    action = FactoryAction::LoadRequested;
                                }
                            }
                        }
                    });
                });
            if !open {
                self.pending_confirm = None;
            }
        }

        action
    }
}
