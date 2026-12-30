// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::*;
use colour_math::{ColourAttributes, IntoRGB, Prop, RGB, ScalarAttributeType};
use colour_math_beigui::ColourAttributeType;
use colour_math_iced_lib::ColourMathInto;
use epaint::mixtures::Mixture;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{MixtureList, MixtureSortColumn, MixtureTableAction};
use iced::mouse;
use iced::widget::{button, column, container, mouse_area, row, scrollable, space, stack, text};
use iced::{Alignment, Color, Element, Length, Padding, Point};

use crate::paint_range_table::PaintTablePopup;

#[derive(Debug, Clone)]
pub enum MixtureListMessage<A> {
    SortBy(MixtureSortColumn),
    RowClicked(String),
    RowDoubleClicked(String),
    RowRightClicked(String, Point),
    MenuAction(A, String),
    DismissMenu,
}

const COL_ID_W: f32 = 68.0;
const COL_NAME_W: f32 = 165.0;
const COL_TARGET_W: f32 = 44.0;
const COL_ATTR_W: f32 = 44.0;
const COL_PROP_W: f32 = 36.0;
const COL_COMPONENTS_W: f32 = 180.0;
const COL_NOTES_W: f32 = 180.0;

pub fn view_mixture_list<'a, M: PaintMedium + 'a, A: Clone + 'a>(
    list: &'a MixtureList<M, A>,
    popup: &'a PaintTablePopup,
) -> Element<'a, MixtureListMessage<A>> {
    let mixtures = list.sorted_mixtures();

    let (id_w, name_w, comp_w, notes_w) = mixtures.iter().fold(
        (COL_ID_W, COL_NAME_W, COL_COMPONENTS_W, COL_NOTES_W),
        |(max_id, max_name, max_comp, max_notes), m| {
            let iw = (m.id.chars().count() as f32 * 7.5 + 16.0).max(max_id);
            let nw = (m.name.chars().count() as f32 * 7.2 + 16.0).max(max_name);
            let cw = (MixtureList::<M, A>::components_summary(m).chars().count() as f32 * 6.8
                + 16.0)
                .max(max_comp);
            let dw = (m.notes.chars().count() as f32 * 6.8 + 16.0).max(max_notes);
            (iw, nw, cw, dw)
        },
    );

    let mut header_row = row![
        header_btn(list, "Id", MixtureSortColumn::Id, id_w),
        header_btn(list, "Name", MixtureSortColumn::Name, name_w),
        container(text("Target").size(12))
            .width(Length::Fixed(COL_TARGET_W))
            .padding(Padding::new(2.0).left(4.0).right(4.0)),
    ]
    .spacing(3)
    .align_y(Alignment::Center);

    for &attr_type in &list.attr_types {
        header_row = header_row.push(header_btn(
            list,
            attr_header(attr_type),
            MixtureSortColumn::Attribute(attr_type),
            COL_ATTR_W,
        ));
    }

    for (idx, header) in M::list_headers().enumerate() {
        header_row = header_row.push(header_btn(
            list,
            header,
            MixtureSortColumn::Property(idx),
            COL_PROP_W,
        ));
    }

    header_row = header_row.push(
        container(text("Components").size(12))
            .width(Length::Fixed(comp_w))
            .padding(Padding::new(2.0).left(4.0).right(4.0)),
    );
    header_row = header_row.push(header_btn(list, "Notes", MixtureSortColumn::Notes, notes_w));

    let mut rows_col = column![header_row].spacing(2);
    for mixture in list.sorted_mixtures() {
        let is_selected = list.selected_key.as_deref() == Some(mixture.id());
        rows_col = rows_col.push(render_mixture_row::<M, A>(
            mixture,
            is_selected,
            &list.attr_types,
            (id_w, name_w, comp_w, notes_w),
        ));
    }

    let table_scroll = scrollable(rows_col)
        .direction(scrollable::Direction::Both {
            vertical: scrollable::Scrollbar::default(),
            horizontal: scrollable::Scrollbar::default(),
        })
        .width(Length::Fill)
        .height(Length::Fill);

    if let Some(ref key) = popup.target_key
        && !list.context_menu.is_empty()
    {
        let mut menu_col: iced::widget::Column<'a, MixtureListMessage<A>> =
            column![text(key.as_str()).size(12)].spacing(3);
        for item in &list.context_menu.items {
            let mut btn = button(text(item.label).size(12))
                .width(Length::Fixed(130.0))
                .padding(Padding::new(3.0).left(8.0).right(8.0));
            if item.enabled {
                btn = btn.on_press(MixtureListMessage::MenuAction(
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
                .on_press(MixtureListMessage::DismissMenu),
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

        let positioned = container(menu)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: popup.position.y.max(0.0),
                left: popup.position.x.max(0.0),
                right: 0.0,
                bottom: 0.0,
            });

        stack![table_scroll, positioned].into()
    } else {
        table_scroll.into()
    }
}

pub fn update_mixture_list<M: PaintMedium, A: Clone>(
    list: &mut MixtureList<M, A>,
    popup: &mut PaintTablePopup,
    msg: &MixtureListMessage<A>,
) -> MixtureTableAction<A> {
    match msg {
        MixtureListMessage::SortBy(col) => {
            popup.target_key = None;
            list.toggle_sort(*col);
            MixtureTableAction::None
        }
        MixtureListMessage::RowClicked(key) => {
            popup.target_key = None;
            list.selected_key = Some(key.clone());
            let now = std::time::Instant::now();
            let is_double = popup.last_click.as_ref().is_some_and(|(prev_k, prev_t)| {
                prev_k == key && now.duration_since(*prev_t).as_millis() < 400
            });
            if is_double {
                popup.last_click = None;
                MixtureTableAction::Activated(key.clone())
            } else {
                popup.last_click = Some((key.clone(), now));
                MixtureTableAction::Selected(key.clone())
            }
        }
        MixtureListMessage::RowDoubleClicked(key) => {
            popup.target_key = None;
            list.selected_key = Some(key.clone());
            MixtureTableAction::Activated(key.clone())
        }
        MixtureListMessage::RowRightClicked(key, pos) => {
            list.selected_key = Some(key.clone());
            popup.target_key = Some(key.clone());
            popup.position = *pos;
            MixtureTableAction::Selected(key.clone())
        }
        MixtureListMessage::MenuAction(act, key) => {
            let k = key.clone();
            popup.target_key = None;
            MixtureTableAction::Action(act.clone(), k)
        }
        MixtureListMessage::DismissMenu => {
            popup.target_key = None;
            MixtureTableAction::None
        }
    }
}

fn header_btn<'a, M: PaintMedium, A: Clone + 'a>(
    list: &MixtureList<M, A>,
    label: &str,
    col: MixtureSortColumn,
    width: f32,
) -> Element<'a, MixtureListMessage<A>> {
    let title = if list.sort_column == col {
        let arrow = if list.sort_ascending { " ▲" } else { " ▼" };
        format!("{label}{arrow}")
    } else {
        label.to_string()
    };

    button(text(title).size(12))
        .width(Length::Fixed(width))
        .padding(Padding::new(2.0).left(4.0).right(4.0))
        .on_press(MixtureListMessage::SortBy(col))
        .into()
}

fn render_mixture_row<'a, M: PaintMedium, A: Clone + 'a>(
    mixture: &'a Mixture<M>,
    is_selected: bool,
    attr_types: &[ColourAttributeType],
    (id_w, name_w, comp_w, notes_w): (f32, f32, f32, f32),
) -> Element<'a, MixtureListMessage<A>> {
    let mix_bg: Color = mixture.colour.cm_into();
    let mix_fg: Color = mixture.colour.best_foreground().into_rgb::<u8>().cm_into();
    let key = mixture.id().to_string();

    let target_bg = mixture
        .targeted_colour
        .map(|rgb| rgb.cm_into())
        .unwrap_or(Color::from_rgb8(0x55, 0x55, 0x55));
    let target_swatch = container(space())
        .width(Length::Fixed(COL_TARGET_W))
        .height(Length::Fixed(20.0))
        .style(move |_| container::Style {
            background: Some(target_bg.into()),
            border: selected_border(is_selected),
            ..container::Style::default()
        });

    let mut cells = row![
        coloured_cell(&mixture.id, mix_bg, mix_fg, id_w, is_selected),
        coloured_cell(&mixture.name, mix_bg, mix_fg, name_w, is_selected),
        target_swatch,
    ]
    .spacing(3)
    .align_y(Alignment::Center);

    for &attr_type in attr_types {
        match attr_type {
            ColourAttributeType::Hue => {
                let hue_bg = mixture
                    .colour
                    .hue_rgb::<u8>()
                    .map(|rgb| rgb.cm_into())
                    .unwrap_or(Color::from_rgb8(0x55, 0x55, 0x55));
                let swatch = container(space())
                    .width(Length::Fixed(COL_ATTR_W))
                    .height(Length::Fixed(20.0))
                    .style(move |_| container::Style {
                        background: Some(hue_bg.into()),
                        border: selected_border(is_selected),
                        ..container::Style::default()
                    });
                cells = cells.push(swatch);
            }
            ColourAttributeType::Value => {
                let val_rgb: RGB<u8> = mixture
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Value);
                let val_fg: Color = val_rgb.best_foreground().into_rgb::<u8>().cm_into();
                let label = format_prop_2dp(*mixture.colour.value());
                cells = cells.push(coloured_cell(
                    &label,
                    val_rgb.cm_into(),
                    val_fg,
                    COL_ATTR_W,
                    is_selected,
                ));
            }
            ColourAttributeType::Chroma => {
                let label = format_prop_2dp(*mixture.colour.chroma());
                cells = cells.push(coloured_cell(
                    &label,
                    mix_bg,
                    mix_fg,
                    COL_ATTR_W,
                    is_selected,
                ));
            }
            ColourAttributeType::Warmth => {
                let wrm_rgb: RGB<u8> = mixture
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Warmth);
                let wrm_fg: Color = wrm_rgb.best_foreground().into_rgb::<u8>().cm_into();
                let label = format_prop_2dp(*mixture.colour.warmth());
                cells = cells.push(coloured_cell(
                    &label,
                    wrm_rgb.cm_into(),
                    wrm_fg,
                    COL_ATTR_W,
                    is_selected,
                ));
            }
            ColourAttributeType::Greyness => {
                let gry_rgb: RGB<u8> = mixture
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Greyness);
                let gry_fg: Color = gry_rgb.best_foreground().into_rgb::<u8>().cm_into();
                let label = format_prop_2dp(*mixture.colour.greyness());
                cells = cells.push(coloured_cell(
                    &label,
                    gry_rgb.cm_into(),
                    gry_fg,
                    COL_ATTR_W,
                    is_selected,
                ));
            }
        }
    }
    for abbrev in mixture.medium.abbrev_values() {
        cells = cells.push(coloured_cell(
            abbrev,
            mix_bg,
            mix_fg,
            COL_PROP_W,
            is_selected,
        ));
    }
    let comp_summary = MixtureList::<M, A>::components_summary(mixture);
    cells = cells.push(coloured_cell(
        &comp_summary,
        mix_bg,
        mix_fg,
        comp_w,
        is_selected,
    ));
    let notes_cell: Element<'a, MixtureListMessage<A>> =
        container(text(mixture.notes.as_str()).size(12))
            .width(Length::Fixed(notes_w))
            .padding(Padding::new(2.0).left(5.0).right(5.0))
            .style(move |_| container::Style {
                border: selected_border(is_selected),
                ..container::Style::default()
            })
            .into();
    cells = cells.push(notes_cell);
    let key_left = key.clone();
    let key_right = key;
    mouse_area(cells)
        .on_press(MixtureListMessage::RowClicked(key_left))
        .on_right_release(MixtureListMessage::RowRightClicked(
            key_right,
            Point::new(120.0, 60.0),
        ))
        .interaction(mouse::Interaction::Pointer)
        .into()
}
fn coloured_cell<'a, A: 'a>(
    label: &str,
    bg: Color,
    fg: Color,
    width: f32,
    is_selected: bool,
) -> Element<'a, MixtureListMessage<A>> {
    container(text(label.to_string()).size(12).color(fg))
        .width(Length::Fixed(width))
        .padding(Padding::new(2.0).left(5.0).right(5.0))
        .style(move |_| container::Style {
            background: Some(bg.into()),
            border: selected_border(is_selected),
            ..container::Style::default()
        })
        .into()
}
fn selected_border(is_selected: bool) -> iced::Border {
    if is_selected {
        iced::Border {
            color: Color::from_rgb8(0x34, 0x98, 0xDB),
            width: 1.5,
            radius: 2.0.into(),
        }
    } else {
        iced::Border {
            radius: 2.0.into(),
            ..iced::Border::default()
        }
    }
}
fn attr_header(attr_type: ColourAttributeType) -> &'static str {
    match attr_type {
        ColourAttributeType::Hue => "Hue",
        ColourAttributeType::Value => "Val",
        ColourAttributeType::Chroma => "Chr",
        ColourAttributeType::Warmth => "Wrm",
        ColourAttributeType::Greyness => "Gry",
    }
}
fn format_prop_2dp(prop: Prop) -> String {
    format!("{:.2}", f64::from_prop(prop))
}
