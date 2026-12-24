// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::*;
use colour_math::{ColourAttributes, IntoRGB, Prop, RGB, ScalarAttributeType};
use colour_math_beigui::ColourAttributeType;
use colour_math_egui_lib::colour::IntoColor32;
use eframe::egui;
use epaint::new_paint::Paint;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{PaintRangeTable, PaintTableAction, SortColumn};

use crate::ShowEpaint;

impl<M: PaintMedium> ShowEpaint for PaintRangeTable<M> {
    type Output = PaintTableAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = PaintTableAction::None;
        let grid_id = ui
            .scope_id()
            .with(self as *const PaintRangeTable<M>)
            .with("paint_range_table");

        let attr_types = self.attr_types.clone();

        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new(grid_id).spacing([4.0, 3.0]).show(ui, |ui| {
                    self.header_button(ui, "Id", SortColumn::Id);
                    self.header_button(ui, "Name", SortColumn::Name);

                    for attr_type in &attr_types {
                        self.header_button(
                            ui,
                            attr_header(*attr_type),
                            SortColumn::Attribute(*attr_type),
                        );
                    }

                    for (idx, header) in M::list_headers().enumerate() {
                        self.header_button(ui, header, SortColumn::Property(idx));
                    }

                    self.header_button(ui, "Notes", SortColumn::Notes);
                    ui.end_row();

                    let paints = self.sorted_paints();
                    for paint in paints {
                        let is_selected = self.selected_key.as_deref() == Some(paint.key());
                        let row_action = render_paint_row(ui, paint, is_selected, &attr_types);
                        if row_action != PaintTableAction::None {
                            action = row_action;
                        }
                        ui.end_row();
                    }
                });
            });

        match &action {
            PaintTableAction::Selected(key)
            | PaintTableAction::EditRequested(key)
            | PaintTableAction::RemoveRequested(key) => {
                self.selected_key = Some(key.clone());
            }
            PaintTableAction::None => {}
        }

        action
    }
}

pub(crate) fn show_table_with_menu<M: PaintMedium, A: PartialEq + Clone>(
    ui: &mut egui::Ui,
    table: &mut PaintRangeTable<M>,
    none_action: A,
    mut on_double_click: impl FnMut(&Paint<M>) -> A,
    mut on_context_menu: impl FnMut(&mut egui::Ui, &Paint<M>) -> A,
) -> A {
    let mut action = none_action.clone();
    let grid_id = ui
        .scope_id()
        .with(table as *const PaintRangeTable<M>)
        .with("paint_range_table_custom");
    let attr_types = table.attr_types.clone();

    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new(grid_id).spacing([4.0, 3.0]).show(ui, |ui| {
                table.header_button(ui, "Id", SortColumn::Id);
                table.header_button(ui, "Name", SortColumn::Name);

                for attr_type in &attr_types {
                    table.header_button(
                        ui,
                        attr_header(*attr_type),
                        SortColumn::Attribute(*attr_type),
                    );
                }

                for (idx, header) in M::list_headers().enumerate() {
                    table.header_button(ui, header, SortColumn::Property(idx));
                }

                table.header_button(ui, "Notes", SortColumn::Notes);
                ui.end_row();

                let mut new_selected: Option<String> = None;
                let paints = table.sorted_paints();
                for paint in paints {
                    let is_selected = table.selected_key.as_deref() == Some(paint.key());
                    let row_act = render_custom_row(
                        ui,
                        paint,
                        is_selected,
                        &attr_types,
                        &mut new_selected,
                        &none_action,
                        &mut on_double_click,
                        &mut on_context_menu,
                    );
                    if row_act != none_action {
                        action = row_act;
                    }
                    ui.end_row();
                }
                if let Some(key) = new_selected {
                    table.selected_key = Some(key);
                }
            });
        });

    action
}

trait HeaderExt {
    fn header_button(&mut self, ui: &mut egui::Ui, label: &str, col: SortColumn);
}

impl<M: PaintMedium> HeaderExt for PaintRangeTable<M> {
    fn header_button(&mut self, ui: &mut egui::Ui, label: &str, col: SortColumn) {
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

fn render_paint_row<M: PaintMedium>(
    ui: &mut egui::Ui,
    paint: &Paint<M>,
    is_selected: bool,
    attr_types: &[ColourAttributeType],
) -> PaintTableAction {
    let mut action = PaintTableAction::None;
    let paint_bg = paint.colour.into_color32();
    let paint_fg = paint
        .colour
        .best_foreground()
        .into_rgb::<u8>()
        .into_color32();

    // 1. Id (painted in paint colour)
    let id_resp = coloured_text_cell(ui, &paint.id, paint_bg, paint_fg, is_selected);
    update_action(&id_resp, paint.key(), &mut action);

    // 2. Name (painted in paint colour)
    let name_resp = coloured_text_cell(ui, &paint.name, paint_bg, paint_fg, is_selected);
    update_action(&name_resp, paint.key(), &mut action);

    // 3. Colour Attributes
    for &attr_type in attr_types {
        match attr_type {
            ColourAttributeType::Hue => {
                let swatch_size = egui::vec2(38.0, 20.0);
                let (rect, resp) = ui.allocate_exact_size(swatch_size, egui::Sense::click());
                if let Some(hue_rgb) = paint.colour.hue_rgb::<u8>() {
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
                update_action(&resp, paint.key(), &mut action);
            }
            ColourAttributeType::Value => {
                let val_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Value);
                let val_fg = val_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*paint.colour.value());
                let resp =
                    coloured_text_cell(ui, &text, val_rgb.into_color32(), val_fg, is_selected);
                update_action(&resp, paint.key(), &mut action);
            }
            ColourAttributeType::Chroma => {
                let text = format_prop_2dp(*paint.colour.chroma());
                let resp = coloured_text_cell(ui, &text, paint_bg, paint_fg, is_selected);
                update_action(&resp, paint.key(), &mut action);
            }
            ColourAttributeType::Warmth => {
                let wrm_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Warmth);
                let wrm_fg = wrm_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*paint.colour.warmth());
                let resp =
                    coloured_text_cell(ui, &text, wrm_rgb.into_color32(), wrm_fg, is_selected);
                update_action(&resp, paint.key(), &mut action);
            }
            ColourAttributeType::Greyness => {
                let gry_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Greyness);
                let gry_fg = gry_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*paint.colour.greyness());
                let resp =
                    coloured_text_cell(ui, &text, gry_rgb.into_color32(), gry_fg, is_selected);
                update_action(&resp, paint.key(), &mut action);
            }
        }
    }

    // 4. Medium Properties (painted in paint colour)
    for abbrev in paint.medium.abbrev_values() {
        let resp = coloured_text_cell(ui, abbrev, paint_bg, paint_fg, is_selected);
        update_action(&resp, paint.key(), &mut action);
    }

    // 5. Notes
    let notes_resp = ui.selectable_label(is_selected, &paint.notes);
    update_action(&notes_resp, paint.key(), &mut action);

    action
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

fn update_action(resp: &egui::Response, key: &str, action: &mut PaintTableAction) {
    if resp.double_clicked() {
        *action = PaintTableAction::EditRequested(key.to_string());
    } else if resp.clicked() && *action == PaintTableAction::None {
        *action = PaintTableAction::Selected(key.to_string());
    }
    resp.context_menu(|ui| {
        ui.label(egui::RichText::new(key).strong());
        ui.separator();
        if ui.button("Edit").clicked() {
            *action = PaintTableAction::EditRequested(key.to_string());
            ui.close();
        }
        if ui.button("Remove").clicked() {
            *action = PaintTableAction::RemoveRequested(key.to_string());
            ui.close();
        }
    });
}

fn attr_header(attr_type: ColourAttributeType) -> &'static str {
    match attr_type {
        ColourAttributeType::Hue => "Hue",
        ColourAttributeType::Value => "Val",
        ColourAttributeType::Chroma => "Chr",
        ColourAttributeType::Warmth => "Wrm",
        ColourAttributeType::Greyness => "Gry",
    }
}

fn format_prop_2dp(prop: Prop) -> String {
    format!("{:.2}", f64::from_prop(prop))
}
#[allow(clippy::too_many_arguments)]
fn render_custom_row<M: PaintMedium, A: PartialEq + Clone>(
    ui: &mut egui::Ui,
    paint: &Paint<M>,
    is_selected: bool,
    attr_types: &[ColourAttributeType],
    selected_key: &mut Option<String>,
    none_action: &A,
    on_double_click: &mut impl FnMut(&Paint<M>) -> A,
    on_context_menu: &mut impl FnMut(&mut egui::Ui, &Paint<M>) -> A,
) -> A {
    let mut action = none_action.clone();
    let paint_bg = paint.colour.into_color32();
    let paint_fg = paint
        .colour
        .best_foreground()
        .into_rgb::<u8>()
        .into_color32();

    let mut handle = |resp: &egui::Response| {
        if resp.clicked() {
            *selected_key = Some(paint.key().to_string());
        }
        if resp.double_clicked() {
            action = on_double_click(paint);
        }
        resp.context_menu(|ui| {
            let menu_act = on_context_menu(ui, paint);
            if menu_act != *none_action {
                action = menu_act;
            }
        });
    };

    handle(&coloured_text_cell(
        ui,
        &paint.id,
        paint_bg,
        paint_fg,
        is_selected,
    ));
    handle(&coloured_text_cell(
        ui,
        &paint.name,
        paint_bg,
        paint_fg,
        is_selected,
    ));

    for &attr_type in attr_types {
        match attr_type {
            ColourAttributeType::Hue => {
                let swatch_size = egui::vec2(38.0, 20.0);
                let (rect, resp) = ui.allocate_exact_size(swatch_size, egui::Sense::click());
                if let Some(hue_rgb) = paint.colour.hue_rgb::<u8>() {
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
                handle(&resp);
            }
            ColourAttributeType::Value => {
                let val_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Value);
                let val_fg = val_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*paint.colour.value());
                handle(&coloured_text_cell(
                    ui,
                    &text,
                    val_rgb.into_color32(),
                    val_fg,
                    is_selected,
                ));
            }
            ColourAttributeType::Chroma => {
                let text = format_prop_2dp(*paint.colour.chroma());
                handle(&coloured_text_cell(
                    ui,
                    &text,
                    paint_bg,
                    paint_fg,
                    is_selected,
                ));
            }
            ColourAttributeType::Warmth => {
                let wrm_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Warmth);
                let wrm_fg = wrm_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*paint.colour.warmth());
                handle(&coloured_text_cell(
                    ui,
                    &text,
                    wrm_rgb.into_color32(),
                    wrm_fg,
                    is_selected,
                ));
            }
            ColourAttributeType::Greyness => {
                let gry_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Greyness);
                let gry_fg = gry_rgb.best_foreground().into_rgb::<u8>().into_color32();
                let text = format_prop_2dp(*paint.colour.greyness());
                handle(&coloured_text_cell(
                    ui,
                    &text,
                    gry_rgb.into_color32(),
                    gry_fg,
                    is_selected,
                ));
            }
        }
    }

    for abbrev in paint.medium.abbrev_values() {
        handle(&coloured_text_cell(
            ui,
            abbrev,
            paint_bg,
            paint_fg,
            is_selected,
        ));
    }

    handle(&ui.selectable_label(is_selected, &paint.notes));
    action
}
