// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::*;
use colour_math::{ColourAttributes, IntoRGB, Prop, RGB, ScalarAttributeType};
use colour_math_beigui::{ColourAttributeType, ColourAttributesDisplay};
use colour_math_egui_lib::ShowColourMath;
use colour_math_egui_lib::colour::IntoColor32;
use eframe::egui;
use epaint::mixtures::Mixture;
use epaint::paint::RangePaint;
use epaint::paint_medium::PaintMedium;

use crate::ShowEpaint;

impl<M: PaintMedium> ShowEpaint for Mixture<M> {
    type Output = ();

    fn show(&mut self, ui: &mut egui::Ui) {
        let mix_bg = self.colour.into_color32();
        let mix_fg = self
            .colour
            .best_foreground()
            .into_rgb::<u8>()
            .into_color32();

        egui::Frame::NONE
            .fill(mix_bg)
            .inner_margin(egui::Margin::same(10))
            .corner_radius(4.0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                egui::Grid::new(ui.scope_id().with(&self.id).with("mix_summary"))
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        let kv = |ui: &mut egui::Ui, k: &str, v: &str| {
                            ui.label(egui::RichText::new(k).color(mix_fg).strong());
                            ui.label(egui::RichText::new(v).color(mix_fg));
                            ui.end_row();
                        };

                        kv(ui, "ID:", &self.id);
                        kv(ui, "Name:", &self.name);

                        if let Some(target) = self.targeted_colour {
                            ui.label(egui::RichText::new("Target:").color(mix_fg).strong());
                            let (rect, _) = ui
                                .allocate_exact_size(egui::vec2(64.0, 18.0), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 2.0, target.into_color32());
                            ui.painter().rect_stroke(
                                rect,
                                2.0,
                                egui::Stroke::new(1.0, mix_fg),
                                egui::StrokeKind::Inside,
                            );
                            ui.end_row();
                        }

                        ui.add_space(6.0);
                        let mut attr_display = ColourAttributesDisplay::builder().build();
                        attr_display.set_colour(Some(&self.colour));
                        attr_display.set_target_colour(self.targeted_colour.as_ref());
                        attr_display.show(ui);
                        ui.add_space(6.0);

                        for prop in self.iter_properties() {
                            kv(
                                ui,
                                &format!("{}:", prop.property_type().name()),
                                prop.value(),
                            );
                        }

                        if !self.notes.is_empty() {
                            kv(ui, "Notes:", &self.notes);
                        }
                    });
            });

        // ui.add_space(6.0);
        // let mut attr_display = ColourAttributesDisplay::builder().build();
        // attr_display.set_colour(Some(&self.colour));
        // attr_display.set_target_colour(self.targeted_colour.as_ref());
        // attr_display.show(ui);

        ui.add_space(6.0);
        ui.label(egui::RichText::new("Component Paints:").strong());
        ui.separator();

        egui::ScrollArea::both()
            .id_salt(("mix_components_inspect", &self.id))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new(ui.scope_id().with(&self.id).with("mix_comp_table"))
                    .spacing([4.0, 3.0])
                    .show(ui, |ui| {
                        let hdr = |ui: &mut egui::Ui, label: &str| {
                            ui.label(egui::RichText::new(label).strong());
                        };
                        hdr(ui, "Parts");
                        hdr(ui, "Range");
                        hdr(ui, "Id");
                        hdr(ui, "Name");
                        hdr(ui, ColourAttributeType::Hue.list_header());
                        hdr(ui, ColourAttributeType::Value.list_header());
                        hdr(ui, ColourAttributeType::Chroma.list_header());
                        hdr(ui, ColourAttributeType::Warmth.list_header());
                        for header in M::list_headers() {
                            hdr(ui, header);
                        }
                        hdr(ui, "Notes");
                        ui.end_row();

                        for (rp, parts) in &self.components {
                            let bg = rp.colour().into_color32();
                            let fg = rp
                                .colour()
                                .best_foreground()
                                .into_rgb::<u8>()
                                .into_color32();

                            coloured_cell(ui, &parts.to_string(), bg, fg);
                            let abbrev = rp.series_id.abbrev_label();
                            let full_range = rp.series_id.to_string();
                            coloured_cell_tip(ui, &abbrev, &full_range, bg, fg);
                            coloured_cell(ui, &rp.paint.id, bg, fg);
                            coloured_cell(ui, &rp.paint.name, bg, fg);

                            let (h_rect, _) = ui
                                .allocate_exact_size(egui::vec2(38.0, 20.0), egui::Sense::hover());
                            if let Some(h_rgb) = rp.colour().hue_rgb::<u8>() {
                                ui.painter().rect_filled(h_rect, 2.0, h_rgb.into_color32());
                            } else {
                                ui.painter().rect_filled(
                                    h_rect,
                                    2.0,
                                    ui.visuals().extreme_bg_color,
                                );
                            }

                            let val_rgb: RGB<u8> =
                                rp.colour().scalar_attribute_rgb(ScalarAttributeType::Value);
                            let val_fg = val_rgb.best_foreground().into_rgb::<u8>().into_color32();
                            coloured_cell(
                                ui,
                                &format_prop_2dp(*rp.colour().value()),
                                val_rgb.into_color32(),
                                val_fg,
                            );

                            coloured_cell(ui, &format_prop_2dp(*rp.colour().chroma()), bg, fg);

                            let wrm_rgb: RGB<u8> = rp
                                .colour()
                                .scalar_attribute_rgb(ScalarAttributeType::Warmth);
                            let wrm_fg = wrm_rgb.best_foreground().into_rgb::<u8>().into_color32();
                            coloured_cell(
                                ui,
                                &format_prop_2dp(*rp.colour().warmth()),
                                wrm_rgb.into_color32(),
                                wrm_fg,
                            );

                            for abbrev in rp.paint.medium.abbrev_values() {
                                coloured_cell(ui, abbrev, bg, fg);
                            }

                            ui.label(&rp.paint.notes);
                            ui.end_row();
                        }
                    });
            });
    }
}

fn coloured_cell(ui: &mut egui::Ui, text: &str, bg: egui::Color32, fg: egui::Color32) {
    egui::Frame::NONE
        .fill(bg)
        .inner_margin(egui::Margin::symmetric(6, 2))
        .corner_radius(2.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(text).color(fg));
        });
}

fn coloured_cell_tip(
    ui: &mut egui::Ui,
    text: &str,
    tip: &str,
    bg: egui::Color32,
    fg: egui::Color32,
) {
    let resp = egui::Frame::NONE
        .fill(bg)
        .inner_margin(egui::Margin::symmetric(6, 2))
        .corner_radius(2.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(text).color(fg));
        });
    resp.response.on_hover_text(tip);
}

fn format_prop_2dp(prop: Prop) -> String {
    format!("{:.2}", f64::from_prop(prop))
}
