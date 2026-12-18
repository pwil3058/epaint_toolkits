// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::str::FromStr;

use epaint::PropertyIfce;
use epaint::paint_medium::{AllPropertiesMedium, PaintMedium};
use epaint_beigui::{
    MediumEditor, SAV_FINISH_CHANGED, SAV_FLUORESCENCE_CHANGED, SAV_GRANULATION_CHANGED,
    SAV_LIGHTFASTNESS_CHANGED, SAV_LUMINESCENCE_CHANGED, SAV_METALLICNESS_CHANGED,
    SAV_OPACITY_CHANGED, SAV_PERMANENCE_CHANGED, SAV_STAINING_CHANGED, SAV_TRANSPARENCY_CHANGED,
};
use iced::alignment::Horizontal;
use iced::widget::{column, container, pick_list, row, text};
use iced::{Alignment, Element, Length};

use crate::text_entry::LABEL_WIDTH;

#[derive(Debug, Clone)]
pub enum AllPropertiesMessage {
    Transparency(&'static str),
    Lightfastness(&'static str),
    Permanence(&'static str),
    Staining(&'static str),
    Granulation(&'static str),
    Opacity(&'static str),
    Finish(&'static str),
    Metallicness(&'static str),
    Fluorescence(&'static str),
    Luminescence(&'static str),
}

pub trait IcedMediumEditor: PaintMedium {
    type Message: std::fmt::Debug + Clone + Send + 'static;

    fn view_medium<'a>(editor: &'a MediumEditor<Self>) -> Element<'a, Self::Message>
    where
        Self: Sized;

    fn update_medium(editor: &mut MediumEditor<Self>, msg: &Self::Message) -> u64
    where
        Self: Sized;
}

fn property_row<'a, P: PropertyIfce, M: Clone + 'a>(
    prop: &P,
    combo_width: f32,
    on_select: impl Fn(&'static str) -> M + 'a,
) -> Element<'a, M> {
    let label = container(text(P::PROMPT).size(12))
        .width(Length::Fixed(LABEL_WIDTH))
        .align_x(Horizontal::Right);

    let picker = pick_list(P::VARIANT_STRS, Some(prop.value()), on_select)
        .width(Length::Fixed(combo_width))
        .text_size(12)
        .padding([2, 6]);

    row![label, picker]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

impl IcedMediumEditor for AllPropertiesMedium {
    type Message = AllPropertiesMessage;

    fn view_medium<'a>(editor: &'a MediumEditor<Self>) -> Element<'a, Self::Message> {
        let combo_width = (f32::from(editor.min_width) - LABEL_WIDTH - 8.0).max(150.0);
        let m = &editor.medium;

        column![
            property_row(
                &m.transparency,
                combo_width,
                AllPropertiesMessage::Transparency
            ),
            property_row(
                &m.lightfastness,
                combo_width,
                AllPropertiesMessage::Lightfastness
            ),
            property_row(&m.permanence, combo_width, AllPropertiesMessage::Permanence),
            property_row(&m.staining, combo_width, AllPropertiesMessage::Staining),
            property_row(
                &m.granulation,
                combo_width,
                AllPropertiesMessage::Granulation
            ),
            property_row(&m.opacity, combo_width, AllPropertiesMessage::Opacity),
            property_row(&m.finish, combo_width, AllPropertiesMessage::Finish),
            property_row(
                &m.metallicness,
                combo_width,
                AllPropertiesMessage::Metallicness
            ),
            property_row(
                &m.fluorescence,
                combo_width,
                AllPropertiesMessage::Fluorescence
            ),
            property_row(
                &m.luminescence,
                combo_width,
                AllPropertiesMessage::Luminescence
            ),
        ]
        .spacing(2)
        .into()
    }

    fn update_medium(editor: &mut MediumEditor<Self>, msg: &Self::Message) -> u64 {
        fn apply<P: PropertyIfce + FromStr>(field: &mut P, val: &str, flag: u64) -> u64 {
            if field.value() != val
                && let Ok(parsed) = P::from_str(val)
            {
                *field = parsed;
                flag
            } else {
                0
            }
        }

        let m = &mut editor.medium;
        match msg {
            AllPropertiesMessage::Transparency(v) => {
                apply(&mut m.transparency, v, SAV_TRANSPARENCY_CHANGED)
            }
            AllPropertiesMessage::Lightfastness(v) => {
                apply(&mut m.lightfastness, v, SAV_LIGHTFASTNESS_CHANGED)
            }
            AllPropertiesMessage::Permanence(v) => {
                apply(&mut m.permanence, v, SAV_PERMANENCE_CHANGED)
            }
            AllPropertiesMessage::Staining(v) => apply(&mut m.staining, v, SAV_STAINING_CHANGED),
            AllPropertiesMessage::Granulation(v) => {
                apply(&mut m.granulation, v, SAV_GRANULATION_CHANGED)
            }
            AllPropertiesMessage::Opacity(v) => apply(&mut m.opacity, v, SAV_OPACITY_CHANGED),
            AllPropertiesMessage::Finish(v) => apply(&mut m.finish, v, SAV_FINISH_CHANGED),
            AllPropertiesMessage::Metallicness(v) => {
                apply(&mut m.metallicness, v, SAV_METALLICNESS_CHANGED)
            }
            AllPropertiesMessage::Fluorescence(v) => {
                apply(&mut m.fluorescence, v, SAV_FLUORESCENCE_CHANGED)
            }
            AllPropertiesMessage::Luminescence(v) => {
                apply(&mut m.luminescence, v, SAV_LUMINESCENCE_CHANGED)
            }
        }
    }
}
