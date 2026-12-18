// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::ColourEditor;
use iced::widget::column;
use iced::{Element, Length};

use crate::attr_display::view_colour_attributes;
use crate::colour_manipulator::{
    ManipulatorMessage, update_colour_manipulator, view_colour_manipulator,
};
use crate::rgb_hex_entry::{RGBHexMessage, update_rgb_hex_entry, view_rgb_hex_entry};

#[derive(Debug, Clone)]
pub enum ColourEditorMessage {
    Hex(RGBHexMessage),
    Manipulator(ManipulatorMessage),
}

pub fn view_colour_editor<'a>(editor: &'a ColourEditor) -> Element<'a, ColourEditorMessage> {
    let width = f32::from(editor.width);

    column![
        view_colour_attributes(&editor.cads),
        view_rgb_hex_entry(&editor.rgb_hex_entry).map(ColourEditorMessage::Hex),
        view_colour_manipulator(&editor.manipulator).map(ColourEditorMessage::Manipulator),
    ]
    .width(Length::Fixed(width))
    .spacing(4)
    .into()
}

pub fn update_colour_editor(editor: &mut ColourEditor, msg: &ColourEditorMessage) -> bool {
    match msg {
        ColourEditorMessage::Hex(hex_msg) => {
            if let Some(new_rgb) = update_rgb_hex_entry(&mut editor.rgb_hex_entry, hex_msg) {
                editor.set_colour(&new_rgb);
                true
            } else {
                false
            }
        }
        ColourEditorMessage::Manipulator(manip_msg) => {
            if update_colour_manipulator(&mut editor.manipulator, manip_msg) {
                let rgb = editor.manipulator.rgb();
                editor.set_colour(&rgb);
                true
            } else {
                false
            }
        }
    }
}
