// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_egui_lib::drawer::Drawer;
use colour_math_egui_lib::{ColourMathInto, IntoColourMath};
use eframe::egui;
use epaint_beigui::{PaintHueWheel, PaintWheelAction};

use crate::ShowEpaint;

impl<A: Clone + PartialEq + Eq> ShowEpaint for PaintHueWheel<A> {
    type Output = PaintWheelAction<A>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = PaintWheelAction::None;
        let wheel = &mut self.wheel;
        let side_dimension = f32::from(wheel.side_dimension);

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for &attr in &wheel.scalar_attributes {
                    ui.radio_value(&mut wheel.scalar_attribute, attr, attr.label());
                }
                ui.add_space(16.0);
                if ui.button("⟲ Recentre").clicked() {
                    wheel.recentre();
                }
            });
            ui.add_space(4.0);

            let (resp, painter) = ui.allocate_painter(
                egui::vec2(side_dimension, side_dimension),
                egui::Sense::click_and_drag(),
            );

            if resp.hovered() {
                let scroll_delta = ui.ctx().input(|i| i.smooth_scroll_delta.y);
                if scroll_delta > 0.0 {
                    wheel.incr_zoom();
                    ui.ctx().request_repaint();
                } else if scroll_delta < 0.0 {
                    wheel.decr_zoom();
                    ui.ctx().request_repaint();
                }
            }

            if resp.dragged() {
                wheel.move_pan_offset(resp.drag_delta().into_cm());
                ui.ctx().request_repaint();
            }

            let pan_offset: egui::Vec2 = wheel.pan_offset.cm_into();
            let drawer = Drawer::new(painter, Some(pan_offset));
            wheel.draw(&drawer);

            if let Some(mouse_pos) = ui.ctx().input(|i| i.pointer.hover_pos())
                && resp.rect.contains(mouse_pos)
            {
                let backend_pt = drawer.transform_pos2(mouse_pos);
                if let Some(tip) = wheel.tooltip_for_point(backend_pt) {
                    egui::containers::Tooltip::always_open(
                        ui.ctx().clone(),
                        ui.layer_id(),
                        egui::Id::unique("paint_wheel_tooltip"),
                        egui::PopupAnchor::Pointer,
                    )
                    .show(|ui| {
                        ui.label(tip);
                    });
                }
                if resp.secondary_clicked()
                    && let Some(shape) = wheel.item_at_point(backend_pt)
                {
                    self.selected_key = Some(shape.id().to_string());
                }
            }

            if !self.context_menu.is_empty() {
                resp.context_menu(|ui| {
                    if let Some(ref key) = self.selected_key.clone() {
                        ui.label(egui::RichText::new(key).strong());
                        ui.separator();
                        for item in &self.context_menu.items {
                            if ui
                                .add_enabled(item.enabled, egui::Button::new(item.label))
                                .clicked()
                            {
                                action = PaintWheelAction::Action(item.action.clone(), key.clone());
                                ui.close();
                            }
                        }
                    } else {
                        ui.label("No paint at cursor");
                    }
                });
            }
        });

        action
    }
}
