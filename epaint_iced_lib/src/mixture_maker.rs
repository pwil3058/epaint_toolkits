// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_iced_lib::{
    ColouredBlockMessage, ColouredBlockUiState, update_coloured_block, view_colour_attributes,
    view_coloured_block,
};
use epaint::PaintMedium;
use epaint_beigui::{MixtureMaker, MixtureMakerAction, MixtureMakerOp};
use iced::widget::{column, row, rule, scrollable, text};
use iced::{Alignment, Element, Length};

use crate::button_bar::view_button_bar;
use crate::mix_components::{
    MixComponentsAction, MixComponentsMessage, update_mix_components, view_mix_components,
};
use crate::text_entry::view_text_entry;

#[derive(Debug, Clone)]
pub enum MixtureMakerMessage {
    NameChanged(String),
    NotesChanged(String),
    Block(ColouredBlockMessage),
    Op(MixtureMakerOp),
    Components(MixComponentsMessage),
}

#[derive(Debug, Default, Clone)]
pub struct MixtureMakerUiState {
    pub block_ui: ColouredBlockUiState,
}

pub fn view_mixture_maker<'a, M: PaintMedium + 'a>(
    maker: &'a MixtureMaker<M>,
    ui_state: &'a MixtureMakerUiState,
) -> Element<'a, MixtureMakerMessage> {
    let width = f32::from(maker.mixed_colour_display.size.width)
        .max(f32::from(maker.name_entry.min_width))
        .max(340.0);

    let parts_header = row![
        text("Palette Paints:").size(12),
        view_button_bar(&maker.zero_parts_button).map(MixtureMakerMessage::Op),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    scrollable(
        column![
            row![
                text("Mix ID:").size(12),
                text(maker.current_mix_id.as_str()).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            view_text_entry(&maker.name_entry, MixtureMakerMessage::NameChanged),
            view_text_entry(&maker.notes_entry, MixtureMakerMessage::NotesChanged),
            view_colour_attributes(&maker.attributes_display),
            view_coloured_block(&maker.mixed_colour_display, &ui_state.block_ui)
                .map(MixtureMakerMessage::Block),
            view_button_bar(&maker.action_buttons).map(MixtureMakerMessage::Op),
            rule::horizontal(1),
            parts_header,
            view_mix_components(&maker.mix_components, width).map(MixtureMakerMessage::Components),
        ]
        .width(Length::Fixed(width))
        .spacing(6),
    )
    .width(Length::Fixed(width + 16.0))
    .height(Length::Fill)
    .into()
}

pub fn update_mixture_maker<M: PaintMedium>(
    maker: &mut MixtureMaker<M>,
    ui_state: &mut MixtureMakerUiState,
    msg: &MixtureMakerMessage,
) -> MixtureMakerAction<M> {
    match msg {
        MixtureMakerMessage::NameChanged(s) => {
            maker.name_entry.text = s.clone();
            MixtureMakerAction::None
        }
        MixtureMakerMessage::NotesChanged(s) => {
            maker.notes_entry.text = s.clone();
            MixtureMakerAction::None
        }
        MixtureMakerMessage::Block(b_msg) => {
            update_coloured_block(
                &mut maker.mixed_colour_display,
                &mut ui_state.block_ui,
                b_msg,
            );
            maker.sync_button_states();
            MixtureMakerAction::None
        }
        MixtureMakerMessage::Op(op) => maker.apply_op(*op),
        MixtureMakerMessage::Components(c_msg) => {
            let act = match update_mix_components(&mut maker.mix_components, c_msg) {
                MixComponentsAction::Changed => {
                    maker.update_colour();
                    MixtureMakerAction::None
                }
                MixComponentsAction::Removed(rp) => {
                    maker.update_colour();
                    MixtureMakerAction::PaintRemoved(rp)
                }
                MixComponentsAction::None => MixtureMakerAction::None,
            };
            maker.sync_button_states();
            act
        }
    }
}
