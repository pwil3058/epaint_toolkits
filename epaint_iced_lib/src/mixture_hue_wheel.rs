// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_iced_lib::{HueWheelMessage, HueWheelUiState, HueWheelView, update_hue_wheel};
use epaint_beigui::{MixtureHueWheel, MixtureWheelAction};
use iced::Element;

#[derive(Debug, Clone)]
pub enum MixtureHueWheelMessage {
    Wheel(HueWheelMessage),
}

#[derive(Debug, Default, Clone)]
pub struct MixtureHueWheelUiState {
    pub wheel_ui: HueWheelUiState,
}

pub fn view_mixture_hue_wheel<'a>(
    mixture_wheel: &'a MixtureHueWheel,
    ui_state: &'a MixtureHueWheelUiState,
    side_dimension: f32,
) -> Element<'a, MixtureHueWheelMessage> {
    HueWheelView::new(
        &mixture_wheel.wheel,
        &mixture_wheel.wheel.scalar_attributes,
        &ui_state.wheel_ui,
    )
    .view(side_dimension)
    .map(MixtureHueWheelMessage::Wheel)
}

pub fn update_mixture_hue_wheel(
    mixture_wheel: &mut MixtureHueWheel,
    ui_state: &mut MixtureHueWheelUiState,
    msg: &MixtureHueWheelMessage,
) -> MixtureWheelAction {
    match msg {
        MixtureHueWheelMessage::Wheel(w_msg) => {
            update_hue_wheel(&mut mixture_wheel.wheel, &mut ui_state.wheel_ui, w_msg);
            match w_msg {
                HueWheelMessage::ShapeClicked(id) => {
                    mixture_wheel.selected_id = Some(id.clone());
                    MixtureWheelAction::Selected(id.clone())
                }
                _ => MixtureWheelAction::None,
            }
        }
    }
}
