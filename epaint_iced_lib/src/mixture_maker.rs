// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::RGB;
use colour_math_iced_lib::{
    ColouredBlockMessage, ColouredBlockUiState, update_coloured_block, view_colour_attributes,
    view_coloured_block,
};
use epaint::PaintMedium;
use epaint_beigui::MixtureMaker;
use iced::widget::{button, column, row, rule, text};
use iced::{Alignment, Element, Length, Padding};

use crate::mix_components::{MixComponentsMessage, update_mix_components, view_mix_components};
use crate::text_entry::view_text_entry;

#[derive(Debug, Clone)]
pub enum MixtureMakerMessage {
    NameChanged(String),
    NotesChanged(String),
    Block(ColouredBlockMessage),
    SetTargetFromSamples,
    ClearTarget,
    ZeroParts,
    Components(MixComponentsMessage),
}

#[derive(Debug, Default, Clone)]
pub struct MixtureMakerUiState {
    pub block_ui: ColouredBlockUiState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixtureMakerAction {
    None,
    TargetChanged(Option<RGB<u8>>),
}

pub fn view_mixture_maker<'a, M: PaintMedium + 'a>(
    maker: &'a MixtureMaker<M>,
    ui_state: &'a MixtureMakerUiState,
) -> Element<'a, MixtureMakerMessage> {
    let width = f32::from(maker.mixed_colour_display.size.width)
        .max(f32::from(maker.name_entry.min_width))
        .max(340.0);

    let mut set_target_btn = button(text("Set Target from Samples").size(12))
        .padding(Padding::new(3.0).left(8.0).right(8.0));
    if maker.mixed_colour_display.has_samples() {
        set_target_btn = set_target_btn.on_press(MixtureMakerMessage::SetTargetFromSamples);
    }

    let mut clear_target_btn =
        button(text("Clear Target").size(12)).padding(Padding::new(3.0).left(8.0).right(8.0));
    if maker.target_rgb.is_some() {
        clear_target_btn = clear_target_btn.on_press(MixtureMakerMessage::ClearTarget);
    }

    let mut parts_header = row![text("Palette Paints:").size(12)]
        .spacing(6)
        .align_y(Alignment::Center);
    if !maker.mix_components.mix_components.is_empty() {
        parts_header = parts_header.push(
            button(text("Zero Parts").size(11))
                .padding([2, 6])
                .on_press(MixtureMakerMessage::ZeroParts),
        );
    }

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
        row![set_target_btn, clear_target_btn]
            .spacing(6)
            .align_y(Alignment::Center),
        rule::horizontal(1),
        parts_header,
        view_mix_components(&maker.mix_components, width).map(MixtureMakerMessage::Components),
    ]
    .width(Length::Fixed(width))
    .spacing(6)
    .into()
}

pub fn update_mixture_maker<M: PaintMedium>(
    maker: &mut MixtureMaker<M>,
    ui_state: &mut MixtureMakerUiState,
    msg: &MixtureMakerMessage,
) -> MixtureMakerAction {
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
            MixtureMakerAction::None
        }
        MixtureMakerMessage::SetTargetFromSamples => {
            if let Some(avg) = maker.mixed_colour_display.average_sample_rgb() {
                maker.target_rgb = Some(avg);
                maker.mixed_colour_display.set_target_colour(Some(&avg));
                maker.attributes_display.set_target_colour(Some(&avg));
                MixtureMakerAction::TargetChanged(Some(avg))
            } else {
                MixtureMakerAction::None
            }
        }
        MixtureMakerMessage::ClearTarget => {
            maker.target_rgb = None;
            maker
                .mixed_colour_display
                .set_target_colour(Option::<&RGB<u8>>::None);
            maker
                .attributes_display
                .set_target_colour(Option::<&RGB<u8>>::None);
            MixtureMakerAction::TargetChanged(None)
        }
        MixtureMakerMessage::ZeroParts => {
            maker.mix_components.zero_all_parts();
            maker.update_colour();
            MixtureMakerAction::None
        }
        MixtureMakerMessage::Components(c_msg) => {
            if update_mix_components(&mut maker.mix_components, c_msg) {
                maker.update_colour();
            }
            MixtureMakerAction::None
        }
    }
}
