// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::*;
use colour_math::{ColourAttributes, IntoRGB, Prop, RGB, ScalarAttributeType};
use colour_math_beigui::ColourAttributeType;
use colour_math_iced_lib::ColourMathInto;
use epaint::new_paint::Paint;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{PaintRangeTable, PaintTableAction, SortColumn};
use iced::mouse;
use iced::widget::{button, column, container, mouse_area, row, scrollable, space, stack, text};
use iced::{Alignment, Color, Element, Length, Padding, Point};

#[derive(Debug, Clone)]
pub enum PaintTableMessage {
    SortBy(SortColumn),
    RowClicked(String),
    RowDoubleClicked(String),
    RowRightClicked(String, Point),
    MenuEdit(String),
    MenuRemove(String),
    DismissMenu,
}

#[derive(Debug, Default, Clone)]
pub struct PaintTablePopup {
    pub target_key: Option<String>,
    pub position: Point,
    last_click: Option<(String, std::time::Instant)>,
}

const COL_ID_W: f32 = 68.0;
const COL_NAME_W: f32 = 165.0;
const COL_ATTR_W: f32 = 44.0;
const COL_PROP_W: f32 = 36.0;
const COL_NOTES_W: f32 = 180.0;

pub fn view_paint_range_table<'a, M: PaintMedium + 'a>(
    table: &'a PaintRangeTable<M>,
    popup: &'a PaintTablePopup,
) -> Element<'a, PaintTableMessage> {
    let paints = table.sorted_paints();

    let (id_w, name_w, notes_w) = paints.iter().fold(
        (COL_ID_W, COL_NAME_W, COL_NOTES_W),
        |(max_id, max_name, max_notes), p| {
            let iw = (p.id.chars().count() as f32 * 7.5 + 16.0).max(max_id);
            let nw = (p.name.chars().count() as f32 * 7.2 + 16.0).max(max_name);
            let dw = (p.notes.chars().count() as f32 * 6.8 + 16.0).max(max_notes);
            (iw, nw, dw)
        },
    );

    let mut header_row = row![
        header_btn(table, "Id", SortColumn::Id, id_w),
        header_btn(table, "Name", SortColumn::Name, name_w),
    ]
    .spacing(3)
    .align_y(Alignment::Center);

    for &attr_type in &table.attr_types {
        header_row = header_row.push(header_btn(
            table,
            attr_header(attr_type),
            SortColumn::Attribute(attr_type),
            COL_ATTR_W,
        ));
    }

    for (idx, &header) in M::LIST_HEADERS.iter().enumerate() {
        header_row = header_row.push(header_btn(
            table,
            header,
            SortColumn::Property(idx),
            COL_PROP_W,
        ));
    }

    header_row = header_row.push(header_btn(table, "Notes", SortColumn::Notes, notes_w));

    let mut rows_col = column![header_row].spacing(2);
    for paint in table.sorted_paints() {
        let is_selected = table.selected_key.as_deref() == Some(paint.key());
        rows_col = rows_col.push(render_paint_row(
            paint,
            is_selected,
            &table.attr_types,
            (id_w, name_w, notes_w),
        ));
    }

    let table_scroll = scrollable(rows_col)
        .direction(scrollable::Direction::Both {
            vertical: scrollable::Scrollbar::default(),
            horizontal: scrollable::Scrollbar::default(),
        })
        .width(Length::Fill)
        .height(Length::Fill);

    if let Some(ref key) = popup.target_key {
        let menu = container(
            column![
                text(key.as_str()).size(12),
                button(text("Edit").size(12))
                    .width(Length::Fixed(90.0))
                    .padding(Padding::new(3.0).left(8.0).right(8.0))
                    .on_press(PaintTableMessage::MenuEdit(key.clone())),
                button(text("Remove").size(12))
                    .width(Length::Fixed(90.0))
                    .padding(Padding::new(3.0).left(8.0).right(8.0))
                    .on_press(PaintTableMessage::MenuRemove(key.clone())),
            ]
            .spacing(3),
        )
        .padding(6)
        .style(|theme: &iced::Theme| {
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

pub fn update_paint_range_table<M: PaintMedium>(
    table: &mut PaintRangeTable<M>,
    popup: &mut PaintTablePopup,
    msg: &PaintTableMessage,
) -> PaintTableAction {
    match msg {
        PaintTableMessage::SortBy(col) => {
            popup.target_key = None;
            table.toggle_sort(*col);
            PaintTableAction::None
        }
        PaintTableMessage::RowClicked(key) => {
            popup.target_key = None;
            table.selected_key = Some(key.clone());
            let now = std::time::Instant::now();
            let is_double = popup.last_click.as_ref().is_some_and(|(prev_k, prev_t)| {
                prev_k == key && now.duration_since(*prev_t).as_millis() < 400
            });
            if is_double {
                popup.last_click = None;
                PaintTableAction::EditRequested(key.clone())
            } else {
                popup.last_click = Some((key.clone(), now));
                PaintTableAction::Selected(key.clone())
            }
        }
        PaintTableMessage::RowDoubleClicked(key) => {
            popup.target_key = None;
            table.selected_key = Some(key.clone());
            PaintTableAction::EditRequested(key.clone())
        }
        PaintTableMessage::RowRightClicked(key, pos) => {
            table.selected_key = Some(key.clone());
            popup.target_key = Some(key.clone());
            popup.position = *pos;
            PaintTableAction::Selected(key.clone())
        }
        PaintTableMessage::MenuEdit(key) => {
            let k = key.clone();
            popup.target_key = None;
            PaintTableAction::EditRequested(k)
        }
        PaintTableMessage::MenuRemove(key) => {
            let k = key.clone();
            popup.target_key = None;
            PaintTableAction::RemoveRequested(k)
        }
        PaintTableMessage::DismissMenu => {
            popup.target_key = None;
            PaintTableAction::None
        }
    }
}
fn header_btn<'a, M: PaintMedium>(
    table: &PaintRangeTable<M>,
    label: &str,
    col: SortColumn,
    width: f32,
) -> Element<'a, PaintTableMessage> {
    let title = if table.sort_column == col {
        let arrow = if table.sort_ascending { " ▲" } else { " ▼" };
        format!("{label}{arrow}")
    } else {
        label.to_string()
    };

    button(text(title).size(12))
        .width(Length::Fixed(width))
        .padding(Padding::new(2.0).left(4.0).right(4.0))
        .on_press(PaintTableMessage::SortBy(col))
        .into()
}

fn render_paint_row<'a, M: PaintMedium>(
    paint: &'a Paint<M>,
    is_selected: bool,
    attr_types: &[ColourAttributeType],
    (id_w, name_w, notes_w): (f32, f32, f32),
) -> Element<'a, PaintTableMessage> {
    let paint_bg: Color = paint.colour.cm_into();
    let paint_fg: Color = paint.colour.best_foreground().into_rgb::<u8>().cm_into();
    let key = paint.key().to_string();

    let mut cells = row![
        coloured_cell(&paint.id, paint_bg, paint_fg, id_w, is_selected),
        coloured_cell(&paint.name, paint_bg, paint_fg, name_w, is_selected),
    ]
    .spacing(3)
    .align_y(Alignment::Center);

    for &attr_type in attr_types {
        match attr_type {
            ColourAttributeType::Hue => {
                let hue_bg = paint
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
                let val_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Value);
                let val_fg: Color = val_rgb.best_foreground().into_rgb::<u8>().cm_into();
                let label = format_prop_2dp(*paint.colour.value());
                cells = cells.push(coloured_cell(
                    &label,
                    val_rgb.cm_into(),
                    val_fg,
                    COL_ATTR_W,
                    is_selected,
                ));
            }
            ColourAttributeType::Chroma => {
                let label = format_prop_2dp(*paint.colour.chroma());
                cells = cells.push(coloured_cell(
                    &label,
                    paint_bg,
                    paint_fg,
                    COL_ATTR_W,
                    is_selected,
                ));
            }
            ColourAttributeType::Warmth => {
                let wrm_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Warmth);
                let wrm_fg: Color = wrm_rgb.best_foreground().into_rgb::<u8>().cm_into();
                let label = format_prop_2dp(*paint.colour.warmth());
                cells = cells.push(coloured_cell(
                    &label,
                    wrm_rgb.cm_into(),
                    wrm_fg,
                    COL_ATTR_W,
                    is_selected,
                ));
            }
            ColourAttributeType::Greyness => {
                let gry_rgb: RGB<u8> = paint
                    .colour
                    .scalar_attribute_rgb(ScalarAttributeType::Greyness);
                let gry_fg: Color = gry_rgb.best_foreground().into_rgb::<u8>().cm_into();
                let label = format_prop_2dp(*paint.colour.greyness());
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

    for abbrev in paint.medium.abbrev_values() {
        cells = cells.push(coloured_cell(
            abbrev,
            paint_bg,
            paint_fg,
            COL_PROP_W,
            is_selected,
        ));
    }

    let notes_cell: Element<'a, PaintTableMessage> = container(text(paint.notes.as_str()).size(12))
        .width(Length::Fixed(notes_w))
        .padding(Padding::new(2.0).left(5.0).right(5.0))
        .style(move |_| container::Style {
            border: selected_border(is_selected),
            ..container::Style::default()
        })
        .into();
    cells = cells.push(notes_cell);
    // let notes_cell: Element<'a, PaintTableMessage> = container(text(paint.notes.as_str()).size(12))
    // .width(Length::Fixed(COL_NOTES_W))
    // .height(Length::Fixed(20.0))
    // .padding(Padding::new(2.0).left(5.0).right(5.0))
    // .style(move |_| container::Style {
    // border: selected_border(is_selected),
    // ..container::Style::default()
    // })
    // .into();
    // cells = cells.push(notes_cell);
    // let notes_cell = container(
    // text(paint.notes.as_str())
    // .size(12)
    // .wrapping(text::Wrapping::None),
    // )
    // .width(Length::Fixed(COL_NOTES_W))
    // .height(Length::Fixed(20.0))
    // .clip(true)
    // .padding(Padding::new(2.0).left(5.0).right(5.0))
    // .style(move |_: &iced::Theme| container::Style {
    // border: selected_border(is_selected),
    // ..container::Style::default()
    // });
    // .style(move |_| container::Style {
    // border: selected_border(is_selected),
    // ..container::Style::default()
    // });
    // let notes_cell = container(text(paint.notes.as_str()).size(12))
    // .width(Length::Fixed(COL_NOTES_W))
    // .padding(Padding::new(2.0).left(5.0).right(5.0))
    // .style(move |_| container::Style {
    // border: selected_border(is_selected),
    // ..container::Style::default()
    // });
    // cells = cells.push(notes_cell);

    let key_left = key.clone();
    let key_right = key;
    mouse_area(cells)
        .on_press(PaintTableMessage::RowClicked(key_left))
        .on_right_release(PaintTableMessage::RowRightClicked(
            key_right,
            Point::new(120.0, 60.0),
        ))
        .interaction(mouse::Interaction::Pointer)
        .into()
}

fn coloured_cell<'a>(
    label: &str,
    bg: Color,
    fg: Color,
    width: f32,
    is_selected: bool,
) -> Element<'a, PaintTableMessage> {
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
