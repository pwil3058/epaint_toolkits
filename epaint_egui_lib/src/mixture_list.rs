// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::*;
use colour_math::{ColourAttributes, IntoRGB, Prop, RGB, ScalarAttributeType};
use colour_math_beigui::ColourAttributeType;
use colour_math_egui_lib::colour::IntoColor32;
use eframe::egui;
use epaint::mixtures::Mixture;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{ContextMenu, MixtureList, MixtureSortColumn, MixtureTableAction};

use crate::ShowEpaint;

impl<M: PaintMedium, A: Clone + PartialEq + Eq> ShowEpaint for MixtureList<M, A> {
    type Output = MixtureTableAction<A>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = MixtureTableAction::None;
        let grid_id = ui
            .scope_id()
            .with(self as *const MixtureList<M, A>)
            .with("mixture_list");

        let attr_types = self.attr_types.clone();
        let context_menu = self.context_menu.clone();

        egui::ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new(grid_id).spacing([4.0, 3.0]).show(ui, |ui| {
                    self.header_button(ui, "Id", MixtureSortColumn::Id);
                    self.header_button(ui, "Name", MixtureSortColumn::Name);
                    ui.add(egui::Label::new(egui::RichText::new("Target").strong()));

                    for attr_type in &attr_types {
                        self.header_button(
                            ui,
                            attr_type.list_header(),
                            MixtureSortColumn::Attribute(*attr_type),
                        );
                    }

                    for (idx, header) in M::list_headers().enumerate() {
                        self.header_button(ui, header, MixtureSortColumn::Property(idx));
                    }

                    ui.add(egui::Label::new(egui::RichText::new("Components").strong()));
                    self.header_button(ui, "Notes", MixtureSortColumn::Notes);
                    ui.end_row();

                    let mixtures = self.sorted_mixtures();
                    for mixture in mixtures {
                        let is_selected = self.selected_key.as_deref() == Some(mixture.id());
                        let row_action = render_mixture_row(
                            ui,
                            mixture,
                            is_selected,
                            &attr_types,
                            &context_menu,
                        );
                        if row_action != MixtureTableAction::None {
                            action = row_action;
                        }
                        ui.end_row();
                    }
                });
            });

        match &action {
            MixtureTableAction::Selected(key)
            | MixtureTableAction::Activated(key)
            | MixtureTableAction::Action(_, key) => {
                self.selected_key = Some(key.clone());
            }
            MixtureTableAction::None => {}
        }

        action
    }
}

trait MixtureHeaderExt {
    fn header_button(&mut self, ui: &mut egui::Ui, label: &str, col: MixtureSortColumn);
}

impl<M: PaintMedium, A: Clone> MixtureHeaderExt for MixtureList<M, A> {
    fn header_button(&mut self, ui: &mut egui::Ui, label: &str, col: MixtureSortColumn) {
        let text = if self.sort_column == col {
            let arrow = if self.sort_ascending { " ▲" } else { " ▼" };
            format!("{label}{arrow}")
        } else {
            label.to_string()
        };

        if ui
            .add(egui::Button::new(egui::RichText::new(text).strong()).frame(false))
            .clicked()
        {
            self.toggle_sort(col);
        }
    }
}

fn render_mixture_row<M: PaintMedium, A: Clone + PartialEq + Eq>(
    ui: &mut egui::Ui,
    mixture: &Mixture<M>,
    is_selected: bool,
    attr_types: &[ColourAttributeType],
    menu: &ContextMenu<A>,
) -> MixtureTableAction<A> {
    let mut action = MixtureTableAction::None;
    let id = mixture.id();
    let mix_bg = mixture.colour.into_color32();
    let mix_fg = mixture
        .colour
        .best_foreground()
        .into_rgb::<u8>()
        .into_color32();

    let id_resp = coloured_text_cell(ui, id, mix_bg, mix_fg, is_selected);
    update_action(&id_resp, id, menu, &mut action);

    let name_resp = coloured_text_cell(ui, &mixture.name, mix_bg, mix_fg, is_selected);
    update_action(&name_resp, id, menu, &mut action);

    let target_resp = target_swatch_cell(ui, mixture.targeted_colour, is_selected);
    update_action(&target_resp, id, menu, &mut action);

    for &attr_type in attr_types {
        match attr_type {
            ColourAttributeType::Hue => {
                let swatch_size = egui::vec2(38.0, 20.0);
                let (rect, resp) = ui.allocate_exact_size(swatch_size, egui::Sense::click());
                if let Some(hue_rgb) = mixture.colour.hue_rgb::<u8>() {
                    ui.painter().rect_filled(rect, 2.0, hue_rgb.into_color32());
                } else {
                    ui.painter()
                        .rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);
                    ui.painter().line_segment(
                        [rect.left_bottom(), rect.right_top()],
                        egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
                    );
                }
                if is_selected {
                    ui.painter().rect_stroke(
                        rect,
                        2.0,
                        egui::Stroke::new(1.5, ui.visuals().selection.stroke.color),
                        egui::StrokeKind::Inside,
                    );
                }
                update_action(&resp, id, menu, &mut action);
            }
            ColourAttributeType::Value => {
                let val_rgb: RGB<u8> = mixture
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Value);
                let val_fg = val_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*mixture.colour.value());
                let resp =
                    coloured_text_cell(ui, &text, val_rgb.into_color32(), val_fg, is_selected);
                update_action(&resp, id, menu, &mut action);
            }
            ColourAttributeType::Chroma => {
                let text = format_prop_2dp(*mixture.colour.chroma());
                let resp = coloured_text_cell(ui, &text, mix_bg, mix_fg, is_selected);
                update_action(&resp, id, menu, &mut action);
            }
            ColourAttributeType::Warmth => {
                let wrm_rgb: RGB<u8> = mixture
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Warmth);
                let wrm_fg = wrm_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*mixture.colour.warmth());
                let resp =
                    coloured_text_cell(ui, &text, wrm_rgb.into_color32(), wrm_fg, is_selected);
                update_action(&resp, id, menu, &mut action);
            }
            ColourAttributeType::Greyness => {
                let gry_rgb: RGB<u8> = mixture
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Greyness);
                let gry_fg = gry_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*mixture.colour.greyness());
                let resp =
                    coloured_text_cell(ui, &text, gry_rgb.into_color32(), gry_fg, is_selected);
                update_action(&resp, id, menu, &mut action);
            }
        }
    }

    for abbrev in mixture.medium.abbrev_values() {
        let resp = coloured_text_cell(ui, abbrev, mix_bg, mix_fg, is_selected);
        update_action(&resp, id, menu, &mut action);
    }

    let comp_summary = MixtureList::<M, A>::components_summary(mixture);
    let comp_resp = coloured_text_cell(ui, &comp_summary, mix_bg, mix_fg, is_selected);
    update_action(&comp_resp, id, menu, &mut action);

    let notes_resp = ui.selectable_label(is_selected, &mixture.notes);
    update_action(&notes_resp, id, menu, &mut action);

    action
}

fn target_swatch_cell(
    ui: &mut egui::Ui,
    target: Option<RGB<u8>>,
    is_selected: bool,
) -> egui::Response {
    let swatch_size = egui::vec2(38.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(swatch_size, egui::Sense::click());
    if let Some(rgb) = target {
        ui.painter().rect_filled(rect, 2.0, rgb.into_color32());
    } else {
        ui.painter()
            .rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_top()],
            egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
        );
    }
    if is_selected {
        ui.painter().rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(1.5, ui.visuals().selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    }
    resp
}

fn coloured_text_cell(
    ui: &mut egui::Ui,
    text: &str,
    bg: egui::Color32,
    fg: egui::Color32,
    is_selected: bool,
) -> egui::Response {
    let mut frame = egui::Frame::NONE
        .fill(bg)
        .inner_margin(egui::Margin::symmetric(6, 2))
        .corner_radius(2.0);
    if is_selected {
        frame = frame.stroke(egui::Stroke::new(1.5, ui.visuals().selection.stroke.color));
    }
    let inner = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.add(
            egui::Label::new(egui::RichText::new(text).color(fg))
                .selectable(false)
                .sense(egui::Sense::click()),
        )
    });
    inner.inner.interact(egui::Sense::click())
}

fn update_action<A: Clone + PartialEq + Eq>(
    resp: &egui::Response,
    key: &str,
    menu: &ContextMenu<A>,
    action: &mut MixtureTableAction<A>,
) {
    if resp.double_clicked() {
        *action = MixtureTableAction::Activated(key.to_string());
    } else if resp.clicked() && *action == MixtureTableAction::None {
        *action = MixtureTableAction::Selected(key.to_string());
    }
    if !menu.is_empty() {
        resp.context_menu(|ui| {
            ui.label(egui::RichText::new(key).strong());
            ui.separator();
            for item in &menu.items {
                if ui
                    .add_enabled(item.enabled, egui::Button::new(item.label))
                    .clicked()
                {
                    *action = MixtureTableAction::Action(item.action.clone(), key.to_string());
                    ui.close();
                }
            }
        });
    }
}

fn format_prop_2dp(prop: Prop) -> String {
    format!("{:.2}", f64::from_prop(prop))
}
