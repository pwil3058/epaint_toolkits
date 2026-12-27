// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_iced_lib::{HueWheelMessage, HueWheelUiState, HueWheelView, update_hue_wheel};
use epaint_beigui::{PaintHueWheel, PaintWheelAction};
use iced::widget::{button, column, container, stack, text};
use iced::{Element, Length, Padding, Point};

#[derive(Debug, Clone)]
pub enum PaintHueWheelMessage<A> {
    Wheel(HueWheelMessage),
    MenuAction(A, String),
    DismissMenu,
}

#[derive(Debug, Default, Clone)]
pub struct PaintHueWheelUiState {
    pub wheel_ui: HueWheelUiState,
    pub menu_target_key: Option<String>,
    pub menu_pos: Point,
}

pub fn view_paint_hue_wheel<'a, A: Clone + 'a>(
    paint_wheel: &'a PaintHueWheel<A>,
    ui_state: &'a PaintHueWheelUiState,
    side_dimension: f32,
) -> Element<'a, PaintHueWheelMessage<A>> {
    let base = HueWheelView::new(
        &paint_wheel.wheel,
        &paint_wheel.wheel.scalar_attributes,
        &ui_state.wheel_ui,
    )
    .view(side_dimension)
    .map(PaintHueWheelMessage::Wheel);

    if let Some(ref key) = ui_state.menu_target_key
        && !paint_wheel.context_menu.is_empty()
    {
        let mut menu_col: iced::widget::Column<'a, PaintHueWheelMessage<A>> =
            column![text(key.as_str()).size(12)].spacing(3);
        for item in &paint_wheel.context_menu.items {
            let mut btn = button(text(item.label).size(12))
                .width(Length::Fixed(130.0))
                .padding(Padding::new(3.0).left(8.0).right(8.0));
            if item.enabled {
                btn = btn.on_press(PaintHueWheelMessage::MenuAction(
                    item.action.clone(),
                    key.clone(),
                ));
            }
            menu_col = menu_col.push(btn);
        }
        menu_col = menu_col.push(
            button(text("Close").size(12))
                .width(Length::Fixed(130.0))
                .padding(Padding::new(3.0).left(8.0).right(8.0))
                .on_press(PaintHueWheelMessage::DismissMenu),
        );

        let menu = container(menu_col).padding(6).style(|theme: &iced::Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(palette.background.strong.color.into()),
                border: iced::Border {
                    color: palette.background.strong.text,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..container::Style::default()
            }
        });

        let menu_h = 34.0 + (paint_wheel.context_menu.items.len() + 1) as f32 * 26.0;
        let positioned = container(menu)
            .width(Length::Fixed(side_dimension))
            .height(Length::Fixed(side_dimension))
            .padding(Padding {
                top: ui_state
                    .menu_pos
                    .y
                    .clamp(0.0, (side_dimension - menu_h).max(0.0)),
                left: ui_state
                    .menu_pos
                    .x
                    .clamp(0.0, (side_dimension - 142.0).max(0.0)),
                right: 0.0,
                bottom: 0.0,
            });

        stack![base, positioned].into()
    } else {
        base
    }
}

pub fn update_paint_hue_wheel<A: Clone>(
    paint_wheel: &mut PaintHueWheel<A>,
    ui_state: &mut PaintHueWheelUiState,
    msg: &PaintHueWheelMessage<A>,
) -> PaintWheelAction<A> {
    match msg {
        PaintHueWheelMessage::Wheel(w_msg) => {
            update_hue_wheel(&mut paint_wheel.wheel, &mut ui_state.wheel_ui, w_msg);
            match w_msg {
                HueWheelMessage::ShapeClicked(id) => {
                    ui_state.menu_target_key = None;
                    paint_wheel.selected_key = Some(id.clone());
                    PaintWheelAction::Selected(id.clone())
                }
                HueWheelMessage::ShapeSecondaryClicked(id, pos) => {
                    paint_wheel.selected_key = Some(id.clone());
                    ui_state.menu_target_key = Some(id.clone());
                    ui_state.menu_pos = *pos;
                    PaintWheelAction::Selected(id.clone())
                }
                _ => PaintWheelAction::None,
            }
        }
        PaintHueWheelMessage::MenuAction(act, key) => {
            ui_state.menu_target_key = None;
            PaintWheelAction::Action(act.clone(), key.clone())
        }
        PaintHueWheelMessage::DismissMenu => {
            ui_state.menu_target_key = None;
            PaintWheelAction::None
        }
    }
}
