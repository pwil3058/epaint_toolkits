// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{
    ManagerRole, PaintRangeManager, PaintTableAction, PaintWheelAction, RangeManagerAction,
};
use iced::widget::{button, column, container, image, row, rule, space, text};
use iced::{Alignment, Element, Length, Padding};
use serde::{Serialize, de::DeserializeOwned};

use crate::icons::get_icon;
use crate::paint_hue_wheel::{
    PaintHueWheelMessage, PaintHueWheelPopup, update_paint_hue_wheel, view_paint_hue_wheel,
};
use crate::paint_range_table::{
    PaintTableMessage, PaintTablePopup, update_paint_range_table, view_paint_range_table,
};

#[derive(Debug, Clone)]
pub enum RangeManagerMessage {
    LoadClicked,
    SelectTab(usize),
    CloseTab(usize),
    Table(PaintTableMessage),
    Wheel(PaintHueWheelMessage),
}

#[derive(Debug, Default, Clone)]
pub struct RangeManagerUiState {
    pub table_popup: PaintTablePopup,
    pub wheel_popup: PaintHueWheelPopup,
}

pub fn view_range_manager<'a, M>(
    manager: &'a PaintRangeManager<M>,
    ui_state: &'a RangeManagerUiState,
) -> Element<'a, RangeManagerMessage>
where
    M: PaintMedium + 'a,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    let icon_name = match manager.role {
        ManagerRole::Paints => "series_paint_load",
        ManagerRole::Standards => "paint_standard_load",
    };

    let load_content: Element<'a, RangeManagerMessage> = if let Some(handle) = get_icon(icon_name) {
        row![
            image(handle)
                .width(Length::Fixed(18.0))
                .height(Length::Fixed(18.0)),
            text("Load Paint Range...").size(12),
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .into()
    } else {
        text("Load Paint Range...").size(12).into()
    };

    let mut top_bar = row![
        button(load_content)
            .padding(Padding::new(3.0).left(8.0).right(8.0))
            .on_press(RangeManagerMessage::LoadClicked),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if !manager.status_message.is_empty() {
        top_bar = top_bar.push(text(manager.status_message.as_str()).size(12));
    }

    if manager.pages.is_empty() {
        let empty = container(
            text("No paint ranges loaded. Click 'Load Paint Range...' to open one.").size(12),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

        return column![top_bar, rule::horizontal(1), empty]
            .width(Length::Fill)
            .height(Length::Fill)
            .spacing(4)
            .into();
    }

    let mut tab_bar = row![].spacing(4).align_y(Alignment::Center);
    for (idx, slot) in manager.pages.iter().enumerate() {
        let is_active = idx == manager.active_tab;
        let title = slot.tab_title();
        let tab_btn = button(text(title).size(12))
            .padding(Padding::new(3.0).left(8.0).right(8.0))
            .style(move |theme: &iced::Theme, status| {
                if is_active {
                    button::primary(theme, status)
                } else {
                    button::secondary(theme, status)
                }
            })
            .on_press(RangeManagerMessage::SelectTab(idx));

        let close_btn = button(text("×").size(12))
            .padding(Padding::new(3.0).left(5.0).right(5.0))
            .on_press(RangeManagerMessage::CloseTab(idx));

        tab_bar = tab_bar.push(
            row![tab_btn, close_btn]
                .spacing(1)
                .align_y(Alignment::Center),
        );
    }

    let body: Element<'a, RangeManagerMessage> = if let Some(page) = manager.active_page() {
        let wheel_side = f32::from(page.hue_wheel.wheel.side_dimension).min(420.0);
        row![
            view_paint_hue_wheel(&page.hue_wheel, &ui_state.wheel_popup, wheel_side)
                .map(RangeManagerMessage::Wheel),
            rule::vertical(1),
            view_paint_range_table(&page.table, &ui_state.table_popup)
                .map(RangeManagerMessage::Table),
        ]
        .height(Length::Fill)
        .spacing(8)
        .into()
    } else {
        space().height(Length::Fill).into()
    };

    column![
        top_bar,
        rule::horizontal(1),
        tab_bar,
        rule::horizontal(1),
        body,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .spacing(4)
    .into()
}

pub fn update_range_manager<M>(
    manager: &mut PaintRangeManager<M>,
    ui_state: &mut RangeManagerUiState,
    msg: &RangeManagerMessage,
) -> RangeManagerAction<M>
where
    M: PaintMedium,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    match msg {
        RangeManagerMessage::LoadClicked => RangeManagerAction::LoadRangeRequested,
        RangeManagerMessage::SelectTab(idx) => {
            ui_state.table_popup.target_key = None;
            ui_state.wheel_popup.target_key = None;
            manager.select_tab(*idx);
            RangeManagerAction::None
        }
        RangeManagerMessage::CloseTab(idx) => {
            ui_state.table_popup.target_key = None;
            ui_state.wheel_popup.target_key = None;
            manager.remove_page(*idx);
            RangeManagerAction::None
        }
        RangeManagerMessage::Table(t_msg) => {
            let act = if let Some(page) = manager.active_page_mut() {
                update_paint_range_table(&mut page.table, &mut ui_state.table_popup, t_msg)
            } else {
                PaintTableAction::None
            };
            match act {
                PaintTableAction::Selected(key) => {
                    if let Some(page) = manager.active_page_mut() {
                        page.hue_wheel.selected_key = Some(key);
                    }
                    RangeManagerAction::None
                }
                PaintTableAction::EditRequested(key) => manager.primary_action_for(&key),
                PaintTableAction::RemoveRequested(key) => match manager.active_range_paint(&key) {
                    Some(rp) => RangeManagerAction::InspectPaint(rp),
                    None => RangeManagerAction::None,
                },
                PaintTableAction::None => RangeManagerAction::None,
            }
        }
        RangeManagerMessage::Wheel(w_msg) => {
            let act = if let Some(page) = manager.active_page_mut() {
                update_paint_hue_wheel(&mut page.hue_wheel, &mut ui_state.wheel_popup, w_msg)
            } else {
                PaintWheelAction::None
            };
            match act {
                PaintWheelAction::Selected(key) => {
                    if let Some(page) = manager.active_page_mut() {
                        page.table.selected_key = Some(key);
                    }
                    RangeManagerAction::None
                }
                PaintWheelAction::EditRequested(key) => manager.primary_action_for(&key),
                PaintWheelAction::RemoveRequested(key) => match manager.active_range_paint(&key) {
                    Some(rp) => RangeManagerAction::InspectPaint(rp),
                    None => RangeManagerAction::None,
                },
                PaintWheelAction::None => RangeManagerAction::None,
            }
        }
    }
}
