// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint_beigui::{ButtonBar, ButtonItem};
use iced::widget::{button, container, image, row, text, tooltip};
use iced::{Alignment, Element, Length, Padding};

use crate::icons::get_icon;

pub fn view_button_bar<'a, A: Clone + 'a>(bar: &'a ButtonBar<A>) -> Element<'a, A> {
    let icon_size = f32::from(bar.icon_size);
    let mut r = row![].spacing(6).align_y(Alignment::Center);

    for item in &bar.items {
        r = r.push(view_button_item(item, icon_size));
    }

    r.into()
}

fn view_button_item<'a, A: Clone + 'a>(item: &'a ButtonItem<A>, icon_size: f32) -> Element<'a, A> {
    let content: Element<'a, A> = match (item.icon_name, item.label) {
        (Some(icon_name), Some(label)) => {
            if let Some(handle) = get_icon(icon_name) {
                row![
                    image(handle)
                        .width(Length::Fixed(icon_size))
                        .height(Length::Fixed(icon_size)),
                    text(label).size(12),
                ]
                .spacing(4)
                .align_y(Alignment::Center)
                .into()
            } else {
                text(label).size(12).into()
            }
        }
        (Some(icon_name), None) => {
            if let Some(handle) = get_icon(icon_name) {
                image(handle)
                    .width(Length::Fixed(icon_size))
                    .height(Length::Fixed(icon_size))
                    .into()
            } else {
                text(item.tooltip.unwrap_or("")).size(12).into()
            }
        }
        (None, Some(label)) => text(label).size(12).into(),
        (None, None) => text("").size(12).into(),
    };

    let mut btn = button(content).padding(Padding::new(3.0).left(8.0).right(8.0));
    if item.enabled {
        btn = btn.on_press(item.action.clone());
    }

    if let Some(tip) = item.tooltip {
        tooltip(
            btn,
            container(text(tip).size(11))
                .padding(Padding::new(3.0).left(6.0).right(6.0))
                .style(container::rounded_box),
            tooltip::Position::Bottom,
        )
        .into()
    } else {
        btn.into()
    }
}
