// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{Palette, RangeManagerAction};
use iced::widget::{button, column, container, image, row, rule, space, text};
use iced::{Alignment, Element, Length, Padding};
use serde::{Serialize, de::DeserializeOwned};

use crate::icons::get_icon;
use crate::mixture_hue_wheel::{
    MixtureHueWheelMessage, MixtureHueWheelUiState, update_mixture_hue_wheel,
    view_mixture_hue_wheel,
};
use crate::mixture_maker::{
    MixtureMakerAction, MixtureMakerMessage, MixtureMakerUiState, update_mixture_maker,
    view_mixture_maker,
};
use crate::range_manager::{RangeManagerMessage, RangeManagerUiState, update_range_manager};

#[derive(Debug, Clone)]
pub enum PaletteMessage {
    ToggleManager,
    Wheel(MixtureHueWheelMessage),
    Maker(MixtureMakerMessage),
    Manager(RangeManagerMessage),
}

#[derive(Debug, Default, Clone)]
pub struct PaletteUiState {
    pub manager_ui: RangeManagerUiState,
    pub wheel_ui: MixtureHueWheelUiState,
    pub maker_ui: MixtureMakerUiState,
}

pub fn view_palette<'a, M>(
    palette: &'a Palette<M>,
    ui_state: &'a PaletteUiState,
) -> Element<'a, PaletteMessage>
where
    M: PaintMedium + 'a,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    let btn_content: Element<'a, PaletteMessage> =
        if let Some(handle) = get_icon("series_paint_load") {
            row![
                image(handle)
                    .width(Length::Fixed(20.0))
                    .height(Length::Fixed(20.0)),
                text("Paint Ranges").size(12),
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .into()
        } else {
            text("Paint Ranges").size(12).into()
        };

    let toolbar = row![
        button(btn_content)
            .padding(Padding::new(3.0).left(8.0).right(8.0))
            .on_press(PaletteMessage::ToggleManager),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let wheel_side = f32::from(palette.hue_wheel.wheel.side_dimension).min(460.0);
    let body = row![
        view_mixture_hue_wheel(&palette.hue_wheel, &ui_state.wheel_ui, wheel_side)
            .map(PaletteMessage::Wheel),
        rule::vertical(1),
        view_mixture_maker(&palette.mixture_maker, &ui_state.maker_ui).map(PaletteMessage::Maker),
    ]
    .spacing(10)
    .height(Length::Fill);

    container(
        column![
            toolbar,
            rule::horizontal(1),
            body,
            space().height(Length::Fill),
        ]
        .spacing(6),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(6)
    .into()
}

pub fn update_palette<M>(
    palette: &mut Palette<M>,
    ui_state: &mut PaletteUiState,
    msg: &PaletteMessage,
) -> RangeManagerAction<M>
where
    M: PaintMedium,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    match msg {
        PaletteMessage::ToggleManager => {
            palette.manager_open = !palette.manager_open;
            RangeManagerAction::None
        }
        PaletteMessage::Wheel(w_msg) => {
            update_mixture_hue_wheel(&mut palette.hue_wheel, &mut ui_state.wheel_ui, w_msg);
            RangeManagerAction::None
        }
        PaletteMessage::Maker(m_msg) => {
            match update_mixture_maker(&mut palette.mixture_maker, &mut ui_state.maker_ui, m_msg) {
                MixtureMakerAction::TargetChanged(target) => {
                    palette.set_target_colour(target.as_ref());
                }
                MixtureMakerAction::PaintRemoved(rp) => {
                    palette.hue_wheel.wheel.remove_item(rp.key());
                }
                MixtureMakerAction::None => {}
            }
            RangeManagerAction::None
        }
        PaletteMessage::Manager(m_msg) => {
            let act =
                update_range_manager(&mut palette.range_manager, &mut ui_state.manager_ui, m_msg);
            match act {
                RangeManagerAction::AddToPalette(rp) => {
                    palette.add_paint(&rp);
                    RangeManagerAction::None
                }
                RangeManagerAction::SetAsTarget(rp) => {
                    palette.set_target_colour(Some(&rp.colour()));
                    RangeManagerAction::None
                }
                other => other,
            }
        }
    }
}
