// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{ColourAttributes, IntoRGB};
use colour_math_egui_lib::colour::IntoColor32;
use eframe::egui;
use epaint::paint::RangePaint;
use epaint::{PaintMedium, TooltipText};
use epaint_beigui::{MixComponent, MixComponents};

use crate::ShowEpaint;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixComponentAction {
    None,
    Changed,
    RemoveRequested,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixComponentsAction<M: PaintMedium> {
    None,
    Changed,
    Removed(RangePaint<M>),
}

impl<M: PaintMedium> ShowEpaint for MixComponent<M> {
    type Output = MixComponentAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = MixComponentAction::None;
        let bg = self.range_paint.colour().into_color32();
        let fg = self
            .range_paint
            .colour()
            .best_foreground()
            .into_rgb::<u8>()
            .into_color32();
        let tip = format!("{}\nParts: {}", self.range_paint.tooltip_text(), self.parts);

        let mut decr_has_focus = false;
        let mut incr_has_focus = false;
        let frame_resp = egui::Frame::NONE
            .fill(bg)
            .corner_radius(4.0)
            .inner_margin(egui::Margin::symmetric(6, 6))
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2(68.0, 44.0));
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        let decr_btn =
                            egui::Button::new(egui::RichText::new("−").color(fg).strong())
                                .frame(false);
                        let decr_resp = ui.add_enabled(self.parts > 0, decr_btn);
                        decr_has_focus = decr_resp.has_focus();
                        if decr_resp.clicked() {
                            self.parts -= 1;
                            action = MixComponentAction::Changed;
                        }

                        ui.label(
                            egui::RichText::new(self.parts.to_string())
                                .color(fg)
                                .strong()
                                .size(14.0),
                        );

                        let incr_btn =
                            egui::Button::new(egui::RichText::new("+").color(fg).strong())
                                .frame(false);
                        let incr_resp = ui.add(incr_btn);
                        incr_has_focus = incr_resp.has_focus();
                        if incr_resp.clicked() {
                            self.parts += 1;
                            action = MixComponentAction::Changed;
                        }
                    });
                });
            });

        let interact = frame_resp
            .response
            .interact(egui::Sense::click())
            .on_hover_text(tip);
        if interact.clicked() {
            interact.request_focus();
            self.parts += 1;
            action = MixComponentAction::Changed;
        }
        if interact.hovered() || interact.has_focus() || decr_has_focus || incr_has_focus {
            let (up, down) = ui.ctx().input(|i| {
                (
                    i.key_pressed(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::ArrowDown),
                )
            });
            if up {
                self.parts += 1;
                action = MixComponentAction::Changed;
            } else if down && self.parts > 0 {
                self.parts -= 1;
                action = MixComponentAction::Changed;
            }
        }
        interact.context_menu(|ui| {
            ui.label(egui::RichText::new(self.range_paint.name()).strong());
            ui.separator();
            if ui.button("Increment (+1)").clicked() {
                self.parts += 1;
                action = MixComponentAction::Changed;
                ui.close();
            }
            if ui
                .add_enabled(self.parts > 0, egui::Button::new("Decrement (-1)"))
                .clicked()
            {
                self.parts -= 1;
                action = MixComponentAction::Changed;
                ui.close();
            }
            if ui.button("Remove from Palette").clicked() {
                action = MixComponentAction::RemoveRequested;
                ui.close();
            }
        });

        action
    }
}

impl<M: PaintMedium> ShowEpaint for MixComponents<M> {
    type Output = MixComponentsAction<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        if self.mix_components.is_empty() {
            ui.label(
                egui::RichText::new("No paints on palette yet. Use Paint Ranges to add paints.")
                    .weak(),
            );
            return MixComponentsAction::None;
        }

        let mut changed = false;
        let mut remove_idx: Option<usize> = None;
        let cols = ((ui.available_width() / 78.0).floor() as usize).max(2);

        egui::Grid::new(ui.scope_id().with("mix_components_grid"))
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                for (idx, component) in self.mix_components.iter_mut().enumerate() {
                    match component.show(ui) {
                        MixComponentAction::Changed => changed = true,
                        MixComponentAction::RemoveRequested => remove_idx = Some(idx),
                        MixComponentAction::None => {}
                    }
                    if (idx + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });

        if let Some(idx) = remove_idx {
            let removed = self.mix_components.remove(idx);
            return MixComponentsAction::Removed(removed.range_paint);
        }

        if changed {
            MixComponentsAction::Changed
        } else {
            MixComponentsAction::None
        }
    }
}
