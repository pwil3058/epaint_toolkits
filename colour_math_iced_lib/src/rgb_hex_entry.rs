// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{ColourAttributes, RGB};
use colour_math_beigui::RGBHexEntry;
use iced::widget::{container, row, text, text_input};
use iced::{Alignment, Element, Length};

use crate::ColourMathInto;

#[derive(Debug, Clone)]
pub enum RGBHexMessage {
    ChannelChanged(usize, String),
}

pub fn view_rgb_hex_entry<'a>(entry: &'a RGBHexEntry) -> Element<'a, RGBHexMessage> {
    let total_width = f32::from(entry.width);
    let mut r = row![].spacing(6).align_y(Alignment::Center);

    for (idx, hex_entry) in entry.entries.iter().enumerate() {
        if let Some(ref lbl) = hex_entry.label {
            let bg: iced::Color = lbl.colour.cm_into();
            let fg: iced::Color = lbl.colour.best_foreground().cm_into();

            let badge = container(text(lbl.label).size(12).color(fg))
                .padding([2, 6])
                .style(move |_theme| container::Style {
                    background: Some(bg.into()),
                    border: iced::Border {
                        radius: 3.0.into(),
                        ..iced::Border::default()
                    },
                    ..container::Style::default()
                });
            r = r.push(badge);
        }

        let val_str = format!("{:02X}", hex_entry.value());
        let input = text_input("00", &val_str)
            .width(Length::Fixed(42.0))
            .size(12)
            .on_input(move |s| RGBHexMessage::ChannelChanged(idx, s));

        r = r.push(input);
    }

    container(r).width(Length::Fixed(total_width)).into()
}

pub fn update_rgb_hex_entry(entry: &mut RGBHexEntry, msg: &RGBHexMessage) -> Option<RGB<u8>> {
    match msg {
        RGBHexMessage::ChannelChanged(idx, text) => {
            let trimmed = text
                .trim()
                .trim_start_matches("0x")
                .trim_start_matches("0X");
            let parsed = if trimmed.is_empty() {
                Some(0u8)
            } else {
                u8::from_str_radix(trimmed, 16).ok()
            };
            if let Some(byte) = parsed
                && let Some(hex_entry) = entry.entries.get(*idx)
                && hex_entry.value() != byte
            {
                hex_entry.set_value(byte);
                return Some(entry.rgb());
            }
            None
        }
    }
}
