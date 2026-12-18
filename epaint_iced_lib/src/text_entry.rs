// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint_beigui::TextEntry;
use iced::alignment::Horizontal;
use iced::widget::{container, row, text, text_input};
use iced::{Alignment, Element, Length};

pub const LABEL_WIDTH: f32 = 145.0;

pub fn view_text_entry<'a, Message: Clone + 'a>(
    entry: &'a TextEntry,
    on_change: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let input_width = (f32::from(entry.min_width) - LABEL_WIDTH - 8.0).max(160.0);

    let label = container(text(entry.prompt).size(12))
        .width(Length::Fixed(LABEL_WIDTH))
        .align_x(Horizontal::Right);

    let input = text_input("", &entry.text)
        .width(Length::Fixed(input_width))
        .size(12)
        .padding([3, 6])
        .on_input(on_change);

    row![label, input]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}
