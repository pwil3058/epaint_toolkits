// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_egui_lib::drawer::Drawer;
use colour_math_egui_lib::{ColourMathInto, IntoColourMath};
use eframe::egui;
use epaint_beigui::{PaintHueWheel, PaintWheelAction};

use crate::ShowEpaint;

impl ShowEpaint for PaintHueWheel {
    type Output = PaintWheelAction;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        show_paint_hue_wheel_with_menu(ui, self, &[("Edit", true), ("Remove", true)])
    }
}

pub(crate) fn show_paint_hue_wheel_with_menu(
    ui: &mut egui::Ui,
    paint_wheel: &mut PaintHueWheel,
    menu_items: &[(&str, bool)],
) -> PaintWheelAction {
    let mut action = PaintWheelAction::None;
    let wheel = &mut paint_wheel.wheel;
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
                paint_wheel.selected_key = Some(shape.id().to_string());
            }
        }

        if let Some(ref key) = paint_wheel.selected_key.clone() {
            resp.context_menu(|ui| {
                ui.label(egui::RichText::new(key).strong());
                ui.separator();
                for (idx, &(label, enabled)) in menu_items.iter().enumerate() {
                    if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                        action = if idx == 0 {
                            PaintWheelAction::EditRequested(key.clone())
                        } else {
                            PaintWheelAction::RemoveRequested(key.clone())
                        };
                        ui.close();
                    }
                }
            });
        }
    });

    action
}
