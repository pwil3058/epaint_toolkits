// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use serde::{Serialize, de::DeserializeOwned};

use colour_math_egui_lib::ShowColourMath;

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
        let mut action = FactoryAction::None;
        let icons = IconSet::from_ctx(ui.ctx());

        // 1. Top Menu / Tool Bar
        egui::Panel::top("paint_factory_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if icons
                    .button(ui, "colln_new", "New", 20.0)
                    .on_hover_text("Clear the editor in preparation for creating a new collection")
                    .clicked()
                {
                    self.request_reset();
                }

                if icons
                    .button(ui, "colln_load", "Load", 20.0)
                    .on_hover_text("Load a paint collection from a file for editing")
                    .clicked()
                {
                    if self.needs_saving() {
                        self.pending_confirm = Some(PendingConfirm::LoadDiscardingRange);
                    } else {
                        action = FactoryAction::LoadRequested;
                    }
                }

                let can_save = self.is_saveable() && self.range_needs_saving();
                if ui
                    .add_enabled_ui(can_save, |ui| {
                        icons
                            .button(ui, "colln_save", "Save", 20.0)
                            .on_hover_text("Save the current collection to the current file")
                    })
                    .inner
                    .clicked()
                {
                    if let Some(path) = self.current_path.clone() {
                        if let Err(err) = self.write_to_file(path) {
                            self.status_message = format!("Save failed: {err}");
                        }
                    } else {
                        action = FactoryAction::SaveAsRequested;
                    }
                }

                if ui
                    .add_enabled_ui(self.is_saveable(), |ui| {
                        icons
                            .button(ui, "colln_save_as", "Save As", 20.0)
                            .on_hover_text("Save the current collection to a nominated file")
                    })
                    .inner
                    .clicked()
                {
                    action = FactoryAction::SaveAsRequested;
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
                    let is_editing = self.paint_editor.is_editing();
                    let can_commit = self.paint_editor.is_ready()
                        && (!is_editing || self.paint_editor.has_changes());

                    let commit_label = if is_editing {
                        "Accept Changes"
                    } else {
                        "Add Paint"
                    };

                    if ui
                        .add_enabled(can_commit, egui::Button::new(commit_label))
                        .clicked()
                    {
                        self.commit_editor_paint();
                    }

                    if ui
                        .add_enabled(
                            is_editing || self.paint_editor.has_changes(),
                            egui::Button::new("New / Reset"),
                        )
                        .clicked()
                    {
                        self.paint_editor.reset();
                        self.paint_table.selected_key = None;
                        self.status_message = "Editor reset".to_string();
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
                    PaintTableAction::Action(op, key) => match op {
                        epaint_beigui::FactoryPaintOp::Edit => self.perform_edit_paint(&key),
                        epaint_beigui::FactoryPaintOp::Remove => self.perform_remove_paint(&key),
                    },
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
                        epaint_beigui::PaintWheelAction::Action(op, key) => match op {
                            epaint_beigui::FactoryPaintOp::Edit => self.request_edit_paint(&key),
                            epaint_beigui::FactoryPaintOp::Remove => {
                                self.request_remove_paint(&key);
                            }
                        },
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
