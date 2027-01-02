// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub(crate) use eframe::egui;

use colour_math_beigui::{ColouredShape, HueWheel};

use crate::drawer::Drawer;
use crate::*;

pub trait ShowHueWheelWithMenu {
    fn show_with_menu<A: Clone + Send + Sync + 'static>(
        &mut self,
        ui: &mut egui::Ui,
        menu_for: impl FnMut(&ColouredShape) -> Option<Vec<(&'static str, A)>>,
    ) -> Option<A>;
}

impl ShowColourMath for HueWheel {
    type Output = ();

    fn show(&mut self, ui: &mut egui::Ui) {
        let _ = self.show_with_menu::<()>(ui, |_| None);
    }
}

impl ShowHueWheelWithMenu for HueWheel {
    fn show_with_menu<A: Clone + Send + Sync + 'static>(
        &mut self,
        ui: &mut egui::Ui,
        mut menu_for: impl FnMut(&ColouredShape) -> Option<Vec<(&'static str, A)>>,
    ) -> Option<A> {
        let mut chosen = None;
        let side_dimension = f32::from(self.side_dimension);

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for &attr in &self.scalar_attributes {
                    ui.radio_value(&mut self.scalar_attribute, attr, attr.label());
                }

                ui.add_space(16.0);

                if ui.button("⟲ Recentre").clicked() {
                    self.recentre();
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

            let pan_offset: egui::Vec2 = self.pan_offset.cm_into();
            let drawer = Drawer::new(painter, Some(pan_offset));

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

            if resp.secondary_clicked()
                && let Some(pos) = resp.interact_pointer_pos()
            {
                let backend_point = drawer.transform_pos2(pos);
                let hit = self
                    .item_at_point(backend_point)
                    .and_then(|cs| menu_for(cs).map(|items| (cs.id().to_string(), items)));
                ui.data_mut(|d| d.insert_temp(resp.id, hit));
            }

            if let Some((id, items)) = ui
                .data(|d| d.get_temp::<Option<(String, Vec<(&'static str, A)>)>>(resp.id))
                .flatten()
            {
                resp.context_menu(|ui| {
                    ui.label(egui::RichText::new(&id).strong());
                    ui.separator();
                    for (label, act) in &items {
                        if ui.button(*label).clicked() {
                            chosen = Some(act.clone());
                            ui.close();
                        }
                    }
                });
            }
        });

        chosen
    }
}
