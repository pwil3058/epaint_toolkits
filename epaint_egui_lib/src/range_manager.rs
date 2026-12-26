// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use serde::{Serialize, de::DeserializeOwned};

use eframe::egui;

use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{ManagerRole, PaintRangeManager, PaintWheelAction, RangeManagerAction};

use crate::paint_hue_wheel::show_paint_hue_wheel_with_menu;
use crate::paint_range_table::show_table_with_menu;
use crate::{IconSet, ShowEpaint};

impl<M: PaintMedium> ShowEpaint for PaintRangeManager<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    type Output = RangeManagerAction<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = RangeManagerAction::None;

        ui.horizontal(|ui| {
            let icon_name = match self.role {
                ManagerRole::Paints => "series_paint_load",
                ManagerRole::Standards => "paint_standard_load",
            };
            let icons = IconSet::from_ctx(ui.ctx());
            if icons
                .button(ui, "Load a paint range file", icon_name, 20.0)
                .clicked()
            {
                action = RangeManagerAction::LoadRangeRequested;
            }
            if !self.status_message.is_empty() {
                ui.separator();
                ui.label(&self.status_message);
            }
        });

        ui.separator();

        if self.pages.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label("No paint ranges loaded. Click the Load icon above to open a range.");
            });
            return action;
        }

        let mut select_tab: Option<usize> = None;
        let mut close_tab: Option<usize> = None;

        ui.horizontal_wrapped(|ui| {
            for (idx, slot) in self.pages.iter().enumerate() {
                let is_active = idx == self.active_tab;
                let title = slot.tab_title();
                if ui.selectable_label(is_active, &title).clicked() {
                    select_tab = Some(idx);
                }
                if ui
                    .small_button("×")
                    .on_hover_text(format!("Close '{title}'"))
                    .clicked()
                {
                    close_tab = Some(idx);
                }
                ui.separator();
            }
        });

        if let Some(idx) = select_tab {
            self.select_tab(idx);
        }
        if let Some(idx) = close_tab {
            self.remove_page(idx);
            return action;
        }

        ui.separator();

        let role = self.role;
        let has_target = self.has_target;

        if let Some(page) = self.active_page_mut() {
            let paint_range = page.paint_range.clone();
            ui.horizontal_top(|ui| {
                let wheel_items: &[(&str, bool)] = match role {
                    ManagerRole::Paints => &[("Add to Palette", true)],
                    ManagerRole::Standards => &[("Set as Target", !has_target)],
                };
                if let PaintWheelAction::EditRequested(key) =
                    show_paint_hue_wheel_with_menu(ui, &mut page.hue_wheel, wheel_items)
                    && let Some(rp) = paint_range.get_range_paint(&key)
                {
                    action = match role {
                        ManagerRole::Paints => RangeManagerAction::AddToPalette(rp),
                        ManagerRole::Standards if !has_target => {
                            RangeManagerAction::SetAsTarget(rp)
                        }
                        _ => RangeManagerAction::None,
                    };
                }
                ui.separator();
                let table_act = show_table_with_menu(
                    ui,
                    &mut page.table,
                    RangeManagerAction::None,
                    |paint| match paint_range.get_range_paint(paint.key()) {
                        Some(rp) => match role {
                            ManagerRole::Paints => RangeManagerAction::AddToPalette(rp),
                            ManagerRole::Standards if !has_target => {
                                RangeManagerAction::SetAsTarget(rp)
                            }
                            _ => RangeManagerAction::InspectPaint(rp),
                        },
                        None => RangeManagerAction::None,
                    },
                    |ui, paint| {
                        let mut menu_act = RangeManagerAction::None;
                        ui.label(egui::RichText::new(paint.key()).strong());
                        ui.separator();
                        if ui.button("Paint Information").clicked() {
                            if let Some(rp) = paint_range.get_range_paint(paint.key()) {
                                menu_act = RangeManagerAction::InspectPaint(rp);
                            }
                            ui.close();
                        }
                        match role {
                            ManagerRole::Paints => {
                                if ui.button("Add to Palette").clicked() {
                                    if let Some(rp) = paint_range.get_range_paint(paint.key()) {
                                        menu_act = RangeManagerAction::AddToPalette(rp);
                                    }
                                    ui.close();
                                }
                            }
                            ManagerRole::Standards => {
                                if ui
                                    .add_enabled(!has_target, egui::Button::new("Set as Target"))
                                    .clicked()
                                {
                                    if let Some(rp) = paint_range.get_range_paint(paint.key()) {
                                        menu_act = RangeManagerAction::SetAsTarget(rp);
                                    }
                                    ui.close();
                                }
                            }
                        }
                        menu_act
                    },
                );
                if table_act != RangeManagerAction::None {
                    action = table_act;
                }
            });
        }

        action
    }
}
