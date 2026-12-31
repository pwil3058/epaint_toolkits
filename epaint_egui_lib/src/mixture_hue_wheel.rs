// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::Shape;
use colour_math_egui_lib::ShowColourMath;
use eframe::egui;
use epaint_beigui::{MixtureHueWheel, MixtureWheelAction};

use crate::ShowEpaint;

impl ShowEpaint for MixtureHueWheel {
    type Output = MixtureWheelAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = MixtureWheelAction::None;
        let resp = self.wheel.show(ui);

        if resp.clicked()
            && let Some(pos) = resp.interact_pointer_pos()
            && let Some(id) = self.wheel.item_at_point(pos)
        {
            self.selected_id = Some(id.clone());
            action = MixtureWheelAction::Selected(id);
        }

        if resp.double_clicked()
            && let Some(pos) = resp.interact_pointer_pos()
            && let Some(id) = self.wheel.item_at_point(pos)
        {
            self.selected_id = Some(id.clone());
            if let Some(shape) = self.wheel.shapes().iter().find(|s| s.id() == id) {
                action = match shape.shape {
                    Shape::Diamond => MixtureWheelAction::InspectMixture(id),
                    Shape::Square => MixtureWheelAction::InspectPaint(id),
                    Shape::Circle => MixtureWheelAction::Selected(id),
                };
            }
        }

        if resp.secondary_clicked()
            && let Some(pos) = resp.interact_pointer_pos()
        {
            self.selected_id = self.wheel.item_at_point(pos);
        }

        if let Some(ref id) = self.selected_id.clone()
            && let Some(menu) = self.menu_for_id(id)
        {
            resp.context_menu(|ui| {
                ui.label(egui::RichText::new(id).strong());
                ui.separator();
                for item in &menu.items {
                    if ui
                        .add_enabled(item.enabled, egui::Button::new(item.label))
                        .clicked()
                    {
                        action = item.action.clone();
                        ui.close();
                    }
                }
            });
        }

        action
    }
}
