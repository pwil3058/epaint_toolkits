// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::marker::PhantomData;

use serde::{Serialize, de::DeserializeOwned};

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math::{Colour, ScalarAttributeType};
use colour_math_beigui::{ColourAttributeType, MakeColouredShape};

use epaint::paint::RangePaint;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;

use crate::{MixtureHueWheel, MixtureMaker, PaintRangeManager};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteAction<M: PaintMedium> {
    None,
    LoadRangeRequested,
    MixtureCommitted(epaint::mixtures::Mixture<M>),
}

#[derive(Debug)]
pub struct Palette<M: PaintMedium> {
    pub range_manager: PaintRangeManager<M>,
    pub manager_open: bool,
    pub mixture_maker: MixtureMaker<M>,
    pub status_message: String,
    pub hue_wheel: MixtureHueWheel,
}

impl<M: PaintMedium> Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn builder() -> PaletteBuilder<M> {
        PaletteBuilder::default()
    }

    pub fn add_paint(&mut self, range_paint: &RangePaint<M>) {
        self.mixture_maker.add_paint(range_paint);
        self.hue_wheel.wheel.add_item(range_paint.coloured_shape());
        self.mixture_maker.sync_button_states();
    }

    pub fn remove_paint(&mut self, key: &str) {
        if self
            .mixture_maker
            .mix_components
            .remove_paint(key)
            .is_some()
        {
            self.mixture_maker.update_colour();
        }
        self.hue_wheel.wheel.remove_item(key);
        self.mixture_maker.sync_button_states();
    }

    pub fn set_target_colour(&mut self, colour: Option<&impl Colour>) {
        let rgb = colour.map(|c| c.into_rgb::<u8>());
        self.mixture_maker.target_rgb = rgb;
        self.mixture_maker
            .mixed_colour_display
            .set_target_colour(rgb.as_ref());
        self.mixture_maker
            .attributes_display
            .set_target_colour(rgb.as_ref());
        self.range_manager.set_target_colour(rgb.as_ref());
        self.hue_wheel.set_target_colour(rgb.as_ref());
        self.mixture_maker.sync_button_states();
    }
}

#[derive(Debug, Default)]
pub struct PaletteBuilder<M: PaintMedium> {
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    display_attr_types: Option<Vec<ColourAttributeType>>,
    _medium: PhantomData<M>,
}

impl<M: PaintMedium> PaletteBuilder<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn table_width(&mut self, width: UFDRNum) -> &mut Self {
        self.table_width = Some(width);
        self
    }

    pub fn table_attr_types(&mut self, attr_types: &[ColourAttributeType]) -> &mut Self {
        self.table_attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn wheel_attr_types(&mut self, attr_types: &[ScalarAttributeType]) -> &mut Self {
        self.wheel_attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn display_attr_types(&mut self, attr_types: &[ColourAttributeType]) -> &mut Self {
        self.display_attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn build(&self) -> Palette<M> {
        let mut mgr_builder = PaintRangeManager::builder();
        if let Some(w) = self.table_width {
            mgr_builder.table_width(w);
        }
        if let Some(ref attrs) = self.table_attr_types {
            mgr_builder.table_attr_types(attrs);
        }
        if let Some(ref attrs) = self.wheel_attr_types {
            mgr_builder.wheel_attr_types(attrs);
        }

        let mut maker_builder = MixtureMaker::builder();
        if let Some(ref attrs) = self.display_attr_types {
            maker_builder.colour_attribute_types(attrs);
        }

        let mut wheel_maker = MixtureHueWheel::builder();
        if let Some(ref wheel_attrs) = self.wheel_attr_types {
            wheel_maker.scalar_attributes(&wheel_attrs);
        }

        Palette {
            range_manager: mgr_builder.build(),
            manager_open: false,
            mixture_maker: maker_builder.build(),
            status_message: String::new(),
            hue_wheel: wheel_maker.build(),
        }
    }
}
