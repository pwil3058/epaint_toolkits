// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{ColourAttributes, RGB};
use colour_math_beigui::RGBHexEntry;
use iced::alignment::Horizontal;
use iced::keyboard::{self, key::Named};
use iced::mouse;
use iced::widget::{button, column, container, mouse_area, row, text, text_input};
use iced::{Alignment, Element, Length, Padding};

use crate::ColourMathInto;

#[derive(Debug, Clone)]
pub enum RGBHexMessage {
    ChannelChanged(usize, String),
    StepUp(usize),
    StepDown(usize),
    Hovered(Option<usize>),
    KeyPressed(keyboard::Key, keyboard::Modifiers),
}

#[derive(Debug, Clone)]
pub struct RGBHexState {
    pub buffers: [String; 3],
    pub last_synced: [u8; 3],
    pub active_channel: Option<usize>,
}

impl Default for RGBHexState {
    fn default() -> Self {
        Self {
            buffers: [String::from("7F"), String::from("7F"), String::from("7F")],
            last_synced: [0x7F, 0x7F, 0x7F],
            active_channel: None,
        }
    }
}

impl RGBHexState {
    pub fn sync_from_entry(&mut self, entry: &RGBHexEntry) {
        for (idx, hex_entry) in entry.entries.iter().enumerate() {
            let v = hex_entry.value();
            if self.last_synced[idx] != v {
                self.last_synced[idx] = v;
                self.buffers[idx] = format!("{v:02X}");
            }
        }
    }
}

pub fn view_rgb_hex_entry<'a>(
    entry: &'a RGBHexEntry,
    state: &'a RGBHexState,
) -> Element<'a, RGBHexMessage> {
    let total_width = f32::from(entry.width);
    let mut r = row![].spacing(6).align_y(Alignment::Center);

    for (idx, hex_entry) in entry.entries.iter().enumerate() {
        if let Some(ref lbl) = hex_entry.label {
            let bg: iced::Color = lbl.colour.cm_into();
            let fg: iced::Color = lbl.colour.best_foreground().cm_into();

            let badge = container(text(lbl.label).size(12).color(fg))
                .padding(Padding::new(2.0).left(6.0).right(6.0))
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

        let current_val = hex_entry.value();
        let fallback;
        let shown = if state.last_synced[idx] == current_val {
            state.buffers[idx].as_str()
        } else {
            fallback = format!("{current_val:02X}");
            fallback.as_str()
        };

        let input = text_input("00", shown)
            .width(Length::Fixed(38.0))
            .size(12)
            .padding(Padding::new(2.0).left(4.0).right(4.0))
            .on_input(move |s| RGBHexMessage::ChannelChanged(idx, s));

        let step_btns = column![
            button(
                text("▲")
                    .size(8)
                    .width(Length::Fill)
                    .align_x(Horizontal::Center),
            )
            .width(Length::Fixed(18.0))
            .height(Length::Fixed(11.0))
            .padding(0)
            .on_press(RGBHexMessage::StepUp(idx)),
            button(
                text("▼")
                    .size(8)
                    .width(Length::Fill)
                    .align_x(Horizontal::Center),
            )
            .width(Length::Fixed(18.0))
            .height(Length::Fixed(11.0))
            .padding(0)
            .on_press(RGBHexMessage::StepDown(idx)),
        ]
        .spacing(1);

        let channel_group =
            mouse_area(row![input, step_btns].spacing(1).align_y(Alignment::Center))
                .on_enter(RGBHexMessage::Hovered(Some(idx)))
                .on_exit(RGBHexMessage::Hovered(None))
                .on_scroll(move |delta| match delta {
                    mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => {
                        if y >= 0.0 {
                            RGBHexMessage::StepUp(idx)
                        } else {
                            RGBHexMessage::StepDown(idx)
                        }
                    }
                });

        r = r.push(channel_group);
    }

    container(r).width(Length::Fixed(total_width)).into()
}

pub fn update_rgb_hex_entry(
    entry: &mut RGBHexEntry,
    state: &mut RGBHexState,
    msg: &RGBHexMessage,
) -> Option<RGB<u8>> {
    state.sync_from_entry(entry);

    match msg {
        RGBHexMessage::Hovered(opt_idx) => {
            if opt_idx.is_some() {
                state.active_channel = *opt_idx;
            }
            None
        }
        RGBHexMessage::ChannelChanged(idx, text) => {
            state.active_channel = Some(*idx);
            let trimmed = text
                .trim()
                .trim_start_matches("0x")
                .trim_start_matches("0X");
            if trimmed.len() > 2 {
                return None;
            }
            if trimmed.is_empty() {
                state.buffers[*idx].clear();
                if let Some(hex_entry) = entry.entries.get(*idx)
                    && hex_entry.value() != 0
                {
                    hex_entry.set_value(0);
                    state.last_synced[*idx] = 0;
                    return Some(entry.rgb());
                }
                return None;
            }
            if let Ok(byte) = u8::from_str_radix(trimmed, 16) {
                state.buffers[*idx] = trimmed.to_ascii_uppercase();
                if let Some(hex_entry) = entry.entries.get(*idx)
                    && hex_entry.value() != byte
                {
                    hex_entry.set_value(byte);
                    state.last_synced[*idx] = byte;
                    return Some(entry.rgb());
                }
            }
            None
        }
        RGBHexMessage::StepUp(idx) => {
            state.active_channel = Some(*idx);
            step_channel(entry, state, *idx, 1)
        }
        RGBHexMessage::StepDown(idx) => {
            state.active_channel = Some(*idx);
            step_channel(entry, state, *idx, -1)
        }
        RGBHexMessage::KeyPressed(key, mods) => {
            let idx = state.active_channel?;
            let step: i16 = if mods.control() {
                16
            } else if mods.shift() {
                1
            } else {
                4
            };
            match key.as_ref() {
                keyboard::Key::Named(Named::ArrowUp) => step_channel(entry, state, idx, step),
                keyboard::Key::Named(Named::ArrowDown) => step_channel(entry, state, idx, -step),
                _ => None,
            }
        }
    }
}

fn step_channel(
    entry: &mut RGBHexEntry,
    state: &mut RGBHexState,
    idx: usize,
    delta: i16,
) -> Option<RGB<u8>> {
    let hex_entry = entry.entries.get(idx)?;
    let cur = hex_entry.value() as i16;
    let next = (cur + delta).clamp(0, 255) as u8;
    if next != hex_entry.value() {
        hex_entry.set_value(next);
        state.last_synced[idx] = next;
        state.buffers[idx] = format!("{next:02X}");
        Some(entry.rgb())
    } else {
        None
    }
}
