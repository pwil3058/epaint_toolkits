// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint::mixtures::MixingSession;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;
use epaint_beigui::{
    MixtureItemOp, MixtureMakerAction, MixtureTableAction, Palette, PaletteAction,
    RangeManagerAction, SessionAction, SessionConfirm,
};
use serde::{Serialize, de::DeserializeOwned};

use crate::{IconSet, ShowEpaint};

impl<M: PaintMedium> ShowEpaint for Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
    MixingSession<M>: Serialize + DeserializeOwned,
{
    type Output = PaletteAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = PaletteAction::None;
        self.session_editor.sync_button_states();

        ui.horizontal(|ui| {
            if let Some(op) = self.session_editor.toolbar.show(ui) {
                let act = self.session_editor.apply_toolbar_op(op);
                if act != SessionAction::None {
                    action = PaletteAction::from(act);
                }
            }

            ui.separator();

            let path_label = self
                .session_editor
                .current_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| String::from("<Unsaved Session>"));
            ui.label(egui::RichText::new(path_label).monospace());

            let icons = IconSet::from_ctx(ui.ctx());
            let (icon_name, tip) = self.session_editor.save_status_icon();
            if let Some(resp) = icons.image(ui, icon_name, 20.0) {
                resp.on_hover_text(tip);
            }

            if !self.session_editor.status_message.is_empty() {
                ui.separator();
                ui.label(&self.session_editor.status_message);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label("Paint Ranges");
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
            });
        });

        ui.separator();

        self.session_editor.notes_entry.show(ui);

        ui.separator();

        egui::ScrollArea::vertical()
            .id_salt("palette_body_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let top_h = f32::from(self.hue_wheel.wheel.side_dimension) + 34.0;
                ui.allocate_ui(egui::vec2(ui.available_width(), top_h), |ui| {
                    ui.horizontal_top(|ui| {
                        self.hue_wheel.show(ui);
                        ui.separator();
                        match self.mixture_maker.show(ui) {
                            MixtureMakerAction::TargetChanged(target) => {
                                self.set_target_colour(target.as_ref());
                            }
                            MixtureMakerAction::PaintRemoved(rp) => {
                                self.remove_paint(rp.key());
                            }
                            MixtureMakerAction::MixtureCommitted(mix) => {
                                self.commit_mixture(mix);
                            }
                            MixtureMakerAction::None => {}
                        }
                    });
                });

                ui.separator();

                match self.session_editor.mixture_list.show(ui) {
                    MixtureTableAction::Selected(id) => {
                        self.session_editor.status_message = format!("Selected '{id}'");
                    }
                    MixtureTableAction::Activated(id) => {
                        if let Some(mix) = self.session_editor.mixture_list.mixture(&id).cloned() {
                            self.edit_mixture(&mix);
                        }
                    }
                    MixtureTableAction::Action(op, id) => {
                        if op == MixtureItemOp::Inspect {
                            self.inspect_mixture(&id);
                        } else if let Some(mix) = self.session_editor.apply_menu_action(op, &id) {
                            self.edit_mixture(&mix);
                        }
                    }
                    MixtureTableAction::None => {}
                }
            });

        if let Some(confirm) = self.session_editor.pending_confirm.clone() {
            let mut close_modal = false;
            egui::Window::new("Confirm Session Action")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ui.ctx(), |ui| {
                    let prompt = match &confirm {
                        SessionConfirm::RemoveMixture(id) => format!("Remove mixture '{id}'?"),
                        SessionConfirm::ResetDiscardingSession => {
                            String::from("Session has unsaved changes! Discard them and reset?")
                        }
                        SessionConfirm::LoadDiscardingSession => {
                            String::from("Session has unsaved changes! Discard them and load?")
                        }
                    };
                    ui.label(prompt);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close_modal = true;
                        }
                        if ui.button("Continue").clicked() {
                            close_modal = true;
                            match confirm {
                                SessionConfirm::RemoveMixture(id) => {
                                    self.remove_mixture_from_wheel(&id);
                                    self.session_editor.perform_remove_mixture(&id);
                                }
                                SessionConfirm::ResetDiscardingSession => {
                                    self.session_editor.unguarded_reset();
                                    self.sync_hue_wheel_from_session();
                                }
                                SessionConfirm::LoadDiscardingSession => {
                                    action = PaletteAction::LoadSessionRequested;
                                }
                            }
                        }
                    });
                });
            if close_modal {
                self.session_editor.pending_confirm = None;
            }
        }

        if self.manager_open {
            let viewport_id = egui::ViewportId::from_hash_of("paint_range_manager_viewport");
            let builder = egui::ViewportBuilder::default()
                .with_title("Paint Range Manager")
                .with_inner_size([960.0, 520.0]);

            ui.ctx()
                .show_viewport_immediate(viewport_id, builder, |ui, _class| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        self.manager_open = false;
                    }
                    match self.range_manager.show(ui) {
                        RangeManagerAction::AddToPalette(rp) => {
                            self.add_paint(&rp);
                        }
                        RangeManagerAction::LoadRangeRequested => {
                            action = PaletteAction::LoadRangeRequested;
                        }
                        RangeManagerAction::None => {}
                    }
                });
        }

        let mut close_ids = Vec::new();
        for mixture in &mut self.inspected_mixtures {
            let viewport_id =
                egui::ViewportId::from_hash_of(("mixture_inspector_viewport", &mixture.id));
            let title = format!("Mixture {}: {}", mixture.id, mixture.name);
            let builder = egui::ViewportBuilder::default()
                .with_title(title)
                .with_inner_size([860.0, 480.0]);

            ui.ctx()
                .show_viewport_immediate(viewport_id, builder, |ui, _class| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        close_ids.push(mixture.id.clone());
                    }
                    mixture.show(ui);
                });
        }
        for id in close_ids {
            self.close_inspected_mixture(&id);
        }

        action
    }
}
