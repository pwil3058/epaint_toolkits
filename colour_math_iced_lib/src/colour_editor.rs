// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::new_colour_editor::ColourEditor;
use iced::widget::{button, checkbox, column, row, space, text};
use iced::{Alignment, Element, Length, Padding};

use crate::colour_manipulator::{
    ColourManipulatorUiState, ManipulatorMessage, update_colour_manipulator,
    view_colour_manipulator,
};
use crate::rgb_hex_entry::{RGBHexMessage, RGBHexState, update_rgb_hex_entry, view_rgb_hex_entry};

#[derive(Debug, Clone)]
pub enum ColourEditorMessage {
    Hex(RGBHexMessage),
    Manipulator(ManipulatorMessage),
    ToggleClamped(bool),
    AutoMatch,
    ToggleAutoMatchOnPaste(bool),
    TakeSample,
}

#[derive(Debug, Default, Clone)]
pub struct ColourEditorUiState {
    pub hex: RGBHexState,
    pub manipulator: ColourManipulatorUiState,
}

pub fn view_colour_editor<'a>(
    editor: &'a ColourEditor,
    ui_state: &'a ColourEditorUiState,
) -> Element<'a, ColourEditorMessage> {
    let width = f32::from(editor.width);
    let clamped = editor.manipulator.hue_modifier.clamped;
    // let clamped = editor.manipulator.clamped();
    let has_samples = editor.manipulator.colour_display.has_samples();
    let auto_match_on_insert = editor.manipulator.colour_display.auto_match_on_insert;

    let clamped_cb = checkbox(clamped)
        .label("Clamped")
        .size(14)
        .text_size(12)
        .on_toggle(ColourEditorMessage::ToggleClamped);

    let mut auto_match_btn =
        button(text("AutoMatch").size(12)).padding(Padding::new(3.0).left(8.0).right(8.0));
    if has_samples {
        auto_match_btn = auto_match_btn.on_press(ColourEditorMessage::AutoMatch);
    }

    let on_paste_cb = checkbox(auto_match_on_insert)
        .label("On Paste?")
        .size(14)
        .text_size(12)
        .on_toggle(ColourEditorMessage::ToggleAutoMatchOnPaste);

    let take_sample_btn = button(text("Take Sample").size(12))
        .padding(Padding::new(3.0).left(8.0).right(8.0))
        .on_press(ColourEditorMessage::TakeSample);

    let footer = row![
        clamped_cb,
        space().width(10),
        auto_match_btn,
        space().width(10),
        on_paste_cb,
        space().width(10),
        take_sample_btn,
    ]
    .align_y(Alignment::Center);

    column![
        view_rgb_hex_entry(&editor.rgb_hex_entry, &ui_state.hex).map(ColourEditorMessage::Hex),
        view_colour_manipulator(&editor.manipulator, &ui_state.manipulator)
            .map(ColourEditorMessage::Manipulator),
        footer,
    ]
    .width(Length::Fixed(width))
    .align_x(Alignment::Center)
    .spacing(4)
    .into()
}

pub fn update_colour_editor(
    editor: &mut ColourEditor,
    ui_state: &mut ColourEditorUiState,
    msg: &ColourEditorMessage,
) -> bool {
    ui_state.hex.sync_from_entry(&editor.rgb_hex_entry);

    match msg {
        ColourEditorMessage::Hex(hex_msg) => {
            if let Some(new_rgb) =
                update_rgb_hex_entry(&mut editor.rgb_hex_entry, &mut ui_state.hex, hex_msg)
            {
                editor.set_colour(&new_rgb);
                ui_state.hex.sync_from_entry(&editor.rgb_hex_entry);
                true
            } else {
                false
            }
        }
        ColourEditorMessage::Manipulator(manip_msg) => {
            if update_colour_manipulator(
                &mut editor.manipulator,
                &mut ui_state.manipulator,
                manip_msg,
            ) {
                let rgb = editor.manipulator.colour_display.colour;
                editor.set_colour(&rgb);
                ui_state.hex.sync_from_entry(&editor.rgb_hex_entry);
                true
            } else {
                false
            }
        }
        ColourEditorMessage::ToggleClamped(enabled) => {
            editor.manipulator.set_clamped(*enabled);
            false
        }
        ColourEditorMessage::AutoMatch => {
            editor
                .manipulator
                .colour_display
                .auto_match_sample_rgb_average();
            let rgb = editor.manipulator.colour_display.colour;
            editor.set_colour(&rgb);
            ui_state.hex.sync_from_entry(&editor.rgb_hex_entry);
            true
        }
        ColourEditorMessage::ToggleAutoMatchOnPaste(enabled) => {
            editor.manipulator.colour_display.auto_match_on_insert = *enabled;
            false
        }
        ColourEditorMessage::TakeSample => {
            editor
                .manipulator
                .colour_display
                .screen_sampler
                .start_selection();
            false
        }
    }
}
