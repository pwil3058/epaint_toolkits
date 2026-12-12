// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub(crate) use eframe::egui;

use colour_math::ScalarAttributeType;
use colour_math_beigui::HueWheel;

use crate::drawer::Drawer;
use crate::*;

pub trait ShowHueWheel {
    fn pan_offset_vec2(&self) -> egui::Vec2;
    fn show(&mut self, ui: &mut egui::Ui, side_dimension: f32);
}

impl ShowHueWheel for HueWheel {
    fn pan_offset_vec2(&self) -> egui::Vec2 {
        self.pan_offset.cm_into()
    }

    fn show(&mut self, ui: &mut egui::Ui, side_dimension: f32) {
        ui.vertical(|ui| {
            // Radio Selector Group forcing projection updates across coordinate layers
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut self.scalar_attribute,
                    ScalarAttributeType::Value,
                    "Value",
                );
                ui.radio_value(
                    &mut self.scalar_attribute,
                    ScalarAttributeType::Chroma,
                    "Chroma",
                );
                ui.radio_value(
                    &mut self.scalar_attribute,
                    ScalarAttributeType::Warmth,
                    "Warmth",
                );

                ui.add_space(160.0);

                if ui.button("⟲ Recentre").clicked() {
                    self.recentre();
                }
            });
            ui.add_space(4.0);

            // Allocate our square canvas interaction bounding footprint box
            let (resp, painter) = ui.allocate_painter(
                egui::vec2(side_dimension, side_dimension),
                egui::Sense::click_and_drag(),
            );

            // Handle Zoom wheel inputs natively via your backend methods
            if resp.hovered() {
                let scroll_delta = ui.ctx().input(|i| i.smooth_scroll_delta.y);
                if scroll_delta > 0.0 {
                    self.incr_zoom();
                    ui.ctx().request_repaint();
                } else if scroll_delta < 0.0 {
                    self.decr_zoom();
                    ui.ctx().request_repaint();
                }
            }

            if resp.dragged() {
                self.move_pan_offset(resp.drag_delta().into_cm());
                ui.ctx().request_repaint();
            }

            let drawer = Drawer::new(painter, Some(self.pan_offset_vec2()));

            self.draw(&drawer);

            if let Some(mouse_pixel_pos) = ui.ctx().input(|i| i.pointer.hover_pos())
                && resp.rect.contains(mouse_pixel_pos)
            {
                let backend_point = drawer.transform_pos2(mouse_pixel_pos);

                if let Some(tooltip_text) = self.tooltip_for_point(backend_point) {
                    let unique_id = egui::Id::unique("drawing_canvas_tooltip");

                    egui::containers::Tooltip::always_open(
                        ui.ctx().clone(),
                        ui.layer_id(),
                        unique_id,
                        egui::PopupAnchor::Pointer,
                    )
                    .show(|ui| {
                        ui.label(tooltip_text);
                    });
                }
            }
        });
    }
}
