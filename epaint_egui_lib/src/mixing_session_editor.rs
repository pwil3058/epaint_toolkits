// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint::mixtures::{MixingSession, Mixture};
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{MixingSessionEditor, MixtureTableAction, SessionAction, SessionConfirm};
use serde::{Serialize, de::DeserializeOwned};

use crate::{IconSet, ShowEpaint};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixingSessionEditorOutput<M: PaintMedium> {
    None,
    Session(SessionAction),
    EditMixture(Mixture<M>),
}

impl<M: PaintMedium> ShowEpaint for MixingSessionEditor<M>
where
    MixingSession<M>: Serialize + DeserializeOwned,
{
    type Output = MixingSessionEditorOutput<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut output = MixingSessionEditorOutput::None;
        self.sync_button_states();

        ui.horizontal(|ui| {
            if let Some(op) = self.toolbar.show(ui) {
                let act = self.apply_toolbar_op(op);
                if act != SessionAction::None {
                    output = MixingSessionEditorOutput::Session(act);
                }
            }

            ui.separator();

            let path_label = self
                .current_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| String::from("<Unsaved Session>"));
            ui.label(egui::RichText::new(path_label).monospace());

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let icons = IconSet::from_ctx(ui.ctx());
                let (icon_name, _tip) = self.save_status_icon();
                icons.image(ui, icon_name, 20.0);
            });
        });

        ui.separator();

        self.notes_entry.show(ui);
        ui.separator();

        match self.mixture_list.show(ui) {
            MixtureTableAction::Selected(id) => {
                self.status_message = format!("Selected '{id}'");
            }
            MixtureTableAction::Activated(id) => {
                if let Some(mix) = self.mixture_list.mixture(&id).cloned() {
                    output = MixingSessionEditorOutput::EditMixture(mix);
                }
            }
            MixtureTableAction::Action(op, id) => {
                if let Some(mix) = self.apply_menu_action(op, &id) {
                    output = MixingSessionEditorOutput::EditMixture(mix);
                }
            }
            MixtureTableAction::None => {}
        }

        if !self.status_message.is_empty() {
            ui.separator();
            ui.label(&self.status_message);
        }

        if let Some(confirm) = self.pending_confirm.clone() {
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
                                    self.perform_remove_mixture(&id);
                                }
                                SessionConfirm::ResetDiscardingSession => {
                                    self.unguarded_reset();
                                }
                                SessionConfirm::LoadDiscardingSession => {
                                    output = MixingSessionEditorOutput::Session(
                                        SessionAction::LoadRequested,
                                    );
                                }
                            }
                        }
                    });
                });
            if close_modal {
                self.pending_confirm = None;
            }
        }

        output
    }
}
