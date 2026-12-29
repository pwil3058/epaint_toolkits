// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{
    PaintRangeManager, PaintTableAction, PaintWheelAction, RangeItemOp, RangeManagerAction,
};
use serde::{Serialize, de::DeserializeOwned};

use crate::ShowEpaint;

impl<M: PaintMedium> ShowEpaint for PaintRangeManager<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    type Output = RangeManagerAction<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = RangeManagerAction::None;

        ui.horizontal(|ui| {
            // let icons = IconSet::from_ctx(ui.ctx());
            // if icons
            // .button(ui, "Load a paint range file", "series_paint_load", 20.0)
            // .clicked()
            // {
            // action = RangeManagerAction::LoadRangeRequested;
            // }
            if let Some(op) = self.toolbar.show(ui) {
                action = self.apply_toolbar_op(op);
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

        let mut triggered_op: Option<(RangeItemOp, String)> = None;
        let mut activated_key: Option<String> = None;

        if let Some(page) = self.active_page_mut() {
            ui.horizontal_top(|ui| {
                match page.hue_wheel.show(ui) {
                    PaintWheelAction::Selected(key) => page.table.selected_key = Some(key),
                    PaintWheelAction::Activated(key) => activated_key = Some(key),
                    PaintWheelAction::Action(op, key) => triggered_op = Some((op, key)),
                    PaintWheelAction::None => {}
                }
                ui.separator();
                match page.table.show(ui) {
                    PaintTableAction::Selected(key) => page.hue_wheel.selected_key = Some(key),
                    PaintTableAction::Activated(key) => activated_key = Some(key),
                    PaintTableAction::Action(op, key) => triggered_op = Some((op, key)),
                    PaintTableAction::None => {}
                }
            });
        }

        if let Some((op, key)) = triggered_op {
            action = self.handle_item_op(op, &key);
        } else if let Some(key) = activated_key {
            action = self.primary_action_for(&key);
        }

        action
    }
}
