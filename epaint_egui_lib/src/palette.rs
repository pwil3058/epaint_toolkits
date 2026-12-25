// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use serde::{Serialize, de::DeserializeOwned};

use colour_math::{ColourAttributes, IntoRGB};
use colour_math_egui_lib::ShowColourMath;
use colour_math_egui_lib::colour::IntoColor32;

use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{Palette, RangeManagerAction};

use crate::{IconSet, ShowEpaint};

impl<M: PaintMedium> ShowEpaint for Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    type Output = RangeManagerAction<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = RangeManagerAction::None;

        // Top toolbar
        ui.horizontal(|ui| {
            let icons = IconSet::from_ctx(ui.ctx());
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
            ui.label("Paint Ranges");
        });

        ui.separator();

        // Mixer metadata, swatch & paint-parts grid
        let width = f32::from(self.width);
        ui.vertical(|ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.y = 6.0;

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Mix ID:").strong());
                ui.label(egui::RichText::new(&self.current_mix_id).monospace());
            });

            self.name_entry.show(ui);
            self.notes_entry.show(ui);

            self.attributes_display.show(ui);
            self.colour_display.show(ui);

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.colour_display.has_samples(),
                        egui::Button::new("Set Target from Samples"),
                    )
                    .on_hover_text("Use average of sampled pixels as target colour")
                    .clicked()
                {
                    self.set_target_from_samples();
                }

                if ui
                    .add_enabled(
                        self.colour_display.target_colour.is_some(),
                        egui::Button::new("Clear Target"),
                    )
                    .clicked()
                {
                    self.clear_target();
                }
            });

            ui.add_space(4.0);
            ui.separator();

            self.show_parts_grid(ui, width);
        });

        // Floating Paint Range Manager window
        if self.manager_open {
            let mut open = self.manager_open;
            egui::Window::new("Paint Range Manager")
                .open(&mut open)
                .resizable(true)
                .default_size(egui::vec2(960.0, 520.0))
                .show(ui.ctx(), |ui| {
                    let mgr_act = self.range_manager.show(ui);
                    match mgr_act {
                        RangeManagerAction::AddToPalette(rp) => {
                            self.add_paint(rp);
                        }
                        RangeManagerAction::SetAsTarget(rp) => {
                            self.set_target_colour(Some(&rp.colour()));
                        }
                        other => action = other,
                    }
                });
            self.manager_open = open;
        }

        action
    }
}

trait PartsGridExt {
    fn show_parts_grid(&mut self, ui: &mut egui::Ui, width: f32);
}

impl<M: PaintMedium> PartsGridExt for Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    fn show_parts_grid(&mut self, ui: &mut egui::Ui, width: f32) {
        if self.slots.is_empty() {
            ui.label(
                egui::RichText::new("No paints on palette yet. Use Paint Ranges to add paints.")
                    .weak(),
            );
            return;
        }

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Palette Paints:").strong());
            if ui.small_button("Zero Parts").clicked() {
                self.reset_mix();
            }
            if ui.small_button("Clear Palette").clicked() {
                self.slots.clear();
                self.reset_mix();
            }
        });

        let mut incr_idx: Option<usize> = None;
        let mut decr_idx: Option<usize> = None;
        let mut remove_idx: Option<usize> = None;

        let cols = ((width / 76.0).floor() as usize).max(2);
        egui::Grid::new(ui.scope_id().with("palette_parts_grid"))
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                for (idx, slot) in self.slots.iter().enumerate() {
                    let bg = slot.colour_u8().into_color32();
                    let fg = slot
                        .colour_u8()
                        .best_foreground()
                        .into_rgb::<u8>()
                        .into_color32();
                    let tip = slot.tooltip_text();

                    let frame_resp = egui::Frame::NONE
                        .fill(bg)
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(6, 6))
                        .show(ui, |ui| {
                            ui.set_min_size(egui::vec2(64.0, 44.0));
                            ui.vertical_centered(|ui| {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("−").color(fg).strong(),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        decr_idx = Some(idx);
                                    }
                                    ui.label(
                                        egui::RichText::new(slot.parts.to_string())
                                            .color(fg)
                                            .strong()
                                            .size(14.0),
                                    );
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("+").color(fg).strong(),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        incr_idx = Some(idx);
                                    }
                                });
                            });
                        });

                    let interact = frame_resp
                        .response
                        .interact(egui::Sense::click())
                        .on_hover_text(tip);
                    if interact.clicked() {
                        incr_idx = Some(idx);
                    }
                    interact.context_menu(|ui| {
                        ui.label(egui::RichText::new(slot.range_paint.name()).strong());
                        ui.separator();
                        if ui.button("Increment (+1)").clicked() {
                            incr_idx = Some(idx);
                            ui.close();
                        }
                        if ui.button("Decrement (-1)").clicked() {
                            decr_idx = Some(idx);
                            ui.close();
                        }
                        if ui.button("Remove from Palette").clicked() {
                            remove_idx = Some(idx);
                            ui.close();
                        }
                    });

                    if (idx + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });

        if let Some(i) = incr_idx {
            self.incr_parts(i);
        }
        if let Some(i) = decr_idx {
            self.decr_parts(i);
        }
        if let Some(i) = remove_idx {
            self.remove_slot(i);
        }
    }
}
