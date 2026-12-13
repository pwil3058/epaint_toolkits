// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::FDRNum;
use colour_math_beigui::{Image, Point, ScreenSampler};
use eframe::egui;

pub trait ShowScreenSampler {
    fn show(&mut self, ctx: &egui::Context) -> Option<Image>;
}

impl ShowScreenSampler for ScreenSampler {
    fn show(&mut self, ctx: &egui::Context) -> Option<Image> {
        // 1. If a capture was queued on the previous frame (after the overlay closed), grab it now
        if let Ok(Some(img)) = self.poll_capture() {
            return Some(img);
        }

        if !self.is_selecting {
            return None;
        }

        let viewport_id = egui::ViewportId::from_hash_of("screen_sampler_overlay");
        let builder = egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_transparent(true)
            .with_fullscreen(true)
            .with_always_on_top();

        ctx.show_viewport_immediate(viewport_id, builder, |ui, _class| {
            // Cancel on Escape or right-click
            if ui.input(|i| {
                i.key_pressed(egui::Key::Escape)
                    || i.pointer.button_clicked(egui::PointerButton::Secondary)
            }) {
                self.cancel();
                return;
            }

            let screen_rect = ui.content_rect();
            let monitor_offset = ui
                .input(|i| i.viewport().outer_rect)
                .map(|r| r.min.to_vec2())
                .unwrap_or(egui::Vec2::ZERO);

            egui::Area::new(egui::Id::unique("screen_sampler_area"))
                .fixed_pos(screen_rect.min)
                .show(ui.ctx(), |ui| {
                    let response = ui.allocate_rect(screen_rect, egui::Sense::drag());
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);

                    if let Some(pos) = response.interact_pointer_pos() {
                        if response.drag_started() || response.dragged() {
                            let abs_pos = pos + monitor_offset;
                            self.update_drag(Point::from([
                                FDRNum::from(abs_pos.x as f64),
                                FDRNum::from(abs_pos.y as f64),
                            ]));
                        }
                    }

                    // Draw red outline around the dragged region (in viewport-local coordinates)
                    if let (Some(p0), Some(p1)) = (self.drag_start, self.drag_current) {
                        let local_p0 = egui::pos2(f64::from(p0.x) as f32, f64::from(p0.y) as f32)
                            - monitor_offset;
                        let local_p1 = egui::pos2(f64::from(p1.x) as f32, f64::from(p1.y) as f32)
                            - monitor_offset;
                        let sel_rect = egui::Rect::from_two_pos(local_p0, local_p1);

                        ui.painter().rect_stroke(
                            sel_rect,
                            0.0,
                            egui::Stroke::new(2.0, egui::Color32::RED),
                            egui::StrokeKind::Outside,
                        );
                    }

                    if response.drag_stopped() {
                        self.finish_selection(ui.ctx().pixels_per_point() as f64);
                        ui.ctx().request_repaint();
                    }
                });
        });

        None
    }
}
