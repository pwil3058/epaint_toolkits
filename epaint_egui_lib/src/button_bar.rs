// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint_beigui::{ButtonBar, ButtonItem};

use crate::{IconSet, ShowEpaint};

impl<A: Clone> ShowEpaint for ButtonBar<A> {
    type Output = Option<A>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut triggered = None;
        let icons = IconSet::from_ctx(ui.ctx());
        let icon_size = f32::from(self.icon_size);

        ui.horizontal(|ui| {
            for item in &self.items {
                if show_button_item(ui, &icons, item, icon_size).clicked() {
                    triggered = Some(item.action.clone());
                }
            }
        });

        triggered
    }
}

fn show_button_item<A>(
    ui: &mut egui::Ui,
    icons: &IconSet,
    item: &ButtonItem<A>,
    icon_size: f32,
) -> egui::Response {
    let tip = item.tooltip.or(item.label).unwrap_or("");
    let resp = ui.add_enabled_ui(item.enabled, |ui| match (item.icon_name, item.label) {
        (Some(icon_name), None) => icons.button(ui, tip, icon_name, icon_size),
        (Some(icon_name), Some(label)) => {
            if let Some(tex) = icons.get(icon_name) {
                ui.add(egui::Button::image_and_text(
                    (tex.id(), egui::vec2(icon_size, icon_size)),
                    label,
                ))
            } else {
                ui.button(label)
            }
        }
        (None, Some(label)) => ui.button(label),
        (None, None) => ui.button(""),
    });

    if let Some(tooltip) = item.tooltip {
        resp.inner.on_hover_text(tooltip)
    } else {
        resp.inner
    }
}
