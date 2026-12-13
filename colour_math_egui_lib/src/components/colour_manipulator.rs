// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::Prop;
use colour_math::{Angle, AsProportion, ColourAttributes, HCV, IntoProp, manipulate::*};
use colour_math_beigui::{ColourManipulator, Point};

use crate::ColourMathFrom;
use crate::clipboard::*;
use crate::colour::IntoColor32;
use crate::widgets::coloured_block::ShowColouredBlock;

pub trait ShowColourManipulator {
    fn show(&mut self, ui: &mut egui::Ui) -> Option<HCV>;
}

impl ShowColourManipulator for ColourManipulator {
    fn show(&mut self, ui: &mut egui::Ui) -> Option<HCV> {
        let content_width = 220.0;
        let content_height = 220.0;
        let side_btn_width = 32.0;
        let button_height = 24.0;

        let current_hcv = self.hcv();
        let offset: Prop = (Prop::ONE / 10u32 * 2u32).into_prop();
        let angle_offset = Angle::from(45);

        let val_incr_hcv = current_hcv.lightened(offset);
        let val_decr_hcv = current_hcv.darkened(offset);
        let chrm_incr_hcv = current_hcv.saturated(offset);
        let chrm_decr_hcv = current_hcv.greyed(offset);
        let hue_left_hcv = current_hcv.rotated(angle_offset);
        let hue_right_hcv = current_hcv.rotated(-angle_offset);

        let val_incr_bg = val_incr_hcv.into_color32();
        let val_decr_bg = val_decr_hcv.into_color32();
        let chrm_incr_bg = chrm_incr_hcv.into_color32();
        let chrm_decr_bg = chrm_decr_hcv.into_color32();
        let hue_left_bg = hue_left_hcv.into_color32();
        let hue_right_bg = hue_right_hcv.into_color32();

        let val_incr_fg = val_incr_hcv.best_foreground().into_color32();
        let val_decr_fg = val_decr_hcv.best_foreground().into_color32();
        let chrm_incr_fg = chrm_incr_hcv.best_foreground().into_color32();
        let chrm_decr_fg = chrm_decr_hcv.best_foreground().into_color32();
        let hue_left_fg = hue_left_hcv.best_foreground().into_color32();
        let hue_right_fg = hue_right_hcv.best_foreground().into_color32();

        let new_delta_size = ui.input(|i| {
            if i.modifiers.ctrl {
                colour_math_beigui::DeltaSize::Small
            } else if i.modifiers.shift {
                colour_math_beigui::DeltaSize::Large
            } else {
                colour_math_beigui::DeltaSize::Normal
            }
        });
        self.set_delta_size(new_delta_size);

        ui.vertical_centered(|ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                let text = egui::RichText::new("Value++").color(val_incr_fg);
                let btn = egui::Button::new(text).fill(val_incr_bg);
                if ui.add_sized([content_width, button_height], btn).clicked() {
                    self.incr_value();
                }
            });

            ui.add_space(4.0);

            ui.horizontal(|ui| {
                let total_row_width = content_width + (side_btn_width * 2.0) + 8.0;
                let left_margin = (ui.available_width() - total_row_width) / 2.0;
                ui.add_space(left_margin.max(0.0));

                let text = egui::RichText::new("<").color(hue_left_fg);
                let btn_left = egui::Button::new(text).fill(hue_left_bg);
                if ui
                    .add_sized([side_btn_width, content_height], btn_left)
                    .clicked()
                {
                    self.rotate_anti_clockwise();
                }

                ui.add_space(4.0);

                let response = self.colour_display.show(
                    ui,
                    &egui::Vec2 {
                        x: content_width,
                        y: content_height,
                    },
                );

                let click_pos = response.interact_pointer_pos().map(|screen_pos| {
                    let local = screen_pos - response.rect.min;
                    Point::cm_from(local) // Convert egui::Vec2 -> your beigui::Point
                });

                response.context_menu(|ui| {
                    let sample = get_clipboard_sample(ui.ctx());

                    if let Some(image) = sample {
                        if ui.button("📋 Paste?").clicked() {
                            if let Some(centre) = click_pos {
                                self.colour_display.insert_image_at(image, centre);
                            }
                            ui.close();
                        }
                    }

                    if ui.button("❌ Delete Active Sample").clicked() {
                        println!("button clicked");
                        //self.colour_display.remove_image_at(point);
                    }
                });

                ui.add_space(4.0);

                let text = egui::RichText::new(">").color(hue_right_fg);
                let btn_right = egui::Button::new(text).fill(hue_right_bg);
                if ui
                    .add_sized([side_btn_width, content_height], btn_right)
                    .clicked()
                {
                    self.rotate_clockwise();
                }
            });

            ui.add_space(4.0);

            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                let text = egui::RichText::new("Value--").color(val_decr_fg);
                let btn = egui::Button::new(text).fill(val_decr_bg);
                if ui.add_sized([content_width, button_height], btn).clicked() {
                    self.decr_value();
                }
            });

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let half_row_width = (content_width + (side_btn_width * 2.0)) / 2.0;
                let footer_margin =
                    (ui.available_width() - (content_width + (side_btn_width * 2.0) + 4.0)) / 2.0;

                ui.add_space(footer_margin.max(0.0));

                let text = egui::RichText::new("Chroma-- / Greyness++").color(chrm_decr_fg);
                let btn_c_down = egui::Button::new(text).fill(chrm_decr_bg);
                if ui
                    .add_sized([half_row_width, button_height], btn_c_down)
                    .clicked()
                {
                    self.decr_chroma();
                }

                ui.add_space(4.0);

                let text = egui::RichText::new("Chroma++ / Greyness--").color(chrm_incr_fg);
                let btn_c_up = egui::Button::new(text).fill(chrm_incr_bg);
                if ui
                    .add_sized([half_row_width, button_height], btn_c_up)
                    .clicked()
                {
                    self.incr_chroma();
                }
            });
        });

        if self.hcv() != current_hcv {
            Some(self.hcv())
        } else {
            None
        }
    }
}
