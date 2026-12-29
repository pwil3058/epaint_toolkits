// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{
    Colour, IntoHCV, LightLevel, MutableColour, Outcome, Sextant,
    angle::Angle,
    fixed_denominator_rational_numbers::UFDRNum,
    hcv::HCV,
    rgb::{IntoRGB, RGB},
};
use colour_math::{RGBConstants, fixed_denominator_rational_numbers::*};

use crate::{ChromaCAD, ColourAttributeDisplayIfce, ColouredBlock, HueCAD, Size, ValueCAD};

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum DeltaSize {
    Small,
    #[default]
    Normal,
    Large,
}

impl DeltaSize {
    pub fn for_value(self) -> Prop {
        match self {
            DeltaSize::Small => 0.0025.into_prop(),
            DeltaSize::Normal => 0.005.into_prop(),
            DeltaSize::Large => 0.01.into_prop(),
        }
    }

    pub fn for_chroma(self) -> Prop {
        match self {
            DeltaSize::Small => 0.005.into_prop(),
            DeltaSize::Normal => 0.01.into_prop(),
            DeltaSize::Large => 0.025.into_prop(),
        }
    }

    pub fn for_hue(self) -> Angle {
        match self {
            DeltaSize::Small => 1.0.into(),
            DeltaSize::Normal => 3.0.into(),
            DeltaSize::Large => 10.0.into(),
        }
    }
}

pub const DECR_LABEL: &'static str = "\u{25C0}";
pub const INCR_LABEL: &'static str = "\u{25B6}";

pub trait AttributeModifierIfce<A: ColourAttributeDisplayIfce> {
    fn cad(&self) -> &impl ColourAttributeDisplayIfce;
    fn button_spacing(&self) -> UFDRNum;
    fn button_size(&self) -> Size;
    fn bar_size(&self) -> Size;
    fn decr(&mut self) -> Option<RGB<u8>>;
    fn incr(&mut self) -> Option<RGB<u8>>;
}

#[derive(Debug, Default)]
pub struct AttributeModifier<A: ColourAttributeDisplayIfce> {
    pub cad: A,
    mutable_colour: MutableColour,
    delta_size: DeltaSize,
    pub clamped: bool,
    pub saved_sextant: Sextant,
    pub bar_size: Size,
    button_width: UFDRNum,
    spacing: UFDRNum,
}

impl<A: ColourAttributeDisplayIfce> AttributeModifier<A> {
    pub fn set_bar_size(&mut self, bar_size: Size) {
        self.bar_size = bar_size;
    }

    pub fn set_mutable_colour(&mut self, mc: MutableColour) {
        if !self.mutable_colour.is_grey() {
            self.saved_sextant = self.mutable_colour.sextant
        }
        self.cad.set_colour(Some(&mc.into_rgb::<u8>()));
        self.mutable_colour = mc;
    }

    pub fn delta_size(&self) -> DeltaSize {
        self.delta_size
    }

    pub fn set_delta_size(&mut self, delta_size: DeltaSize) {
        self.delta_size = delta_size;
    }

    pub fn set_clamped(&mut self, clamped: bool) {
        self.clamped = clamped
    }
}

impl<A: ColourAttributeDisplayIfce> AttributeModifierIfce<A> for AttributeModifier<HueCAD> {
    fn cad(&self) -> &impl ColourAttributeDisplayIfce {
        &self.cad
    }

    fn bar_size(&self) -> Size {
        self.bar_size
    }

    fn button_size(&self) -> Size {
        Size {
            width: self.button_width,
            height: self.bar_size.height,
        }
    }

    fn button_spacing(&self) -> UFDRNum {
        self.spacing
    }

    fn decr(&mut self) -> Option<RGB<u8>> {
        match self
            .mutable_colour
            .rotate(-self.delta_size.for_hue(), self.clamped)
        {
            Outcome::Ok(mc) | Outcome::Clamped(mc) | Outcome::Accommodated(mc) => {
                Some(mc.into_rgb())
            }
            Outcome::NoChange => None,
        }
    }

    fn incr(&mut self) -> Option<RGB<u8>> {
        match self
            .mutable_colour
            .rotate(self.delta_size.for_hue(), self.clamped)
        {
            Outcome::Ok(mc) | Outcome::Clamped(mc) | Outcome::Accommodated(mc) => {
                Some(mc.into_rgb())
            }
            Outcome::NoChange => None,
        }
    }
}

impl<A: ColourAttributeDisplayIfce> AttributeModifierIfce<A> for AttributeModifier<ValueCAD> {
    fn cad(&self) -> &impl ColourAttributeDisplayIfce {
        &self.cad
    }

    fn bar_size(&self) -> Size {
        self.bar_size
    }

    fn button_size(&self) -> Size {
        Size {
            width: self.button_width,
            height: self.bar_size.height,
        }
    }

    fn button_spacing(&self) -> UFDRNum {
        self.spacing
    }

    fn decr(&mut self) -> Option<RGB<u8>> {
        match self
            .mutable_colour
            .decr_value(self.delta_size.for_value(), self.clamped)
        {
            Outcome::Ok(mc) | Outcome::Clamped(mc) | Outcome::Accommodated(mc) => {
                Some(mc.into_rgb())
            }
            Outcome::NoChange => None,
        }
    }

    fn incr(&mut self) -> Option<RGB<u8>> {
        match self
            .mutable_colour
            .incr_value(self.delta_size.for_value(), self.clamped)
        {
            Outcome::Ok(mc) | Outcome::Clamped(mc) | Outcome::Accommodated(mc) => {
                Some(mc.into_rgb())
            }
            Outcome::NoChange => None,
        }
    }
}

impl AttributeModifier<ChromaCAD> {
    pub fn set_saved_sextant(&mut self, saved_sextant: Sextant) {
        self.saved_sextant = saved_sextant;
    }
}

impl<A: ColourAttributeDisplayIfce> AttributeModifierIfce<A> for AttributeModifier<ChromaCAD> {
    fn cad(&self) -> &impl ColourAttributeDisplayIfce {
        &self.cad
    }

    fn bar_size(&self) -> Size {
        self.bar_size
    }

    fn button_size(&self) -> Size {
        Size {
            width: self.button_width,
            height: self.bar_size.height,
        }
    }

    fn button_spacing(&self) -> UFDRNum {
        self.spacing
    }

    fn decr(&mut self) -> Option<RGB<u8>> {
        match self
            .mutable_colour
            .decr_chroma(self.delta_size.for_chroma(), self.clamped)
        {
            Outcome::Ok(mc) | Outcome::Clamped(mc) | Outcome::Accommodated(mc) => {
                Some(mc.into_rgb())
            }
            Outcome::NoChange => None,
        }
    }

    fn incr(&mut self) -> Option<RGB<u8>> {
        match self.mutable_colour.incr_chroma(
            self.delta_size.for_chroma(),
            self.clamped,
            self.saved_sextant,
        ) {
            Outcome::Ok(mc) | Outcome::Clamped(mc) | Outcome::Accommodated(mc) => {
                Some(mc.into_rgb())
            }
            Outcome::NoChange => None,
        }
    }
}

#[derive(Debug)]
pub struct ColourManipulator {
    mutable_colour: MutableColour,
    pub hue_modifier: AttributeModifier<HueCAD>,
    pub value_modifier: AttributeModifier<ValueCAD>,
    pub chroma_modifier: AttributeModifier<ChromaCAD>,
    pub colour_display: ColouredBlock,
    pub button_width: UFDRNum,
    pub bar_size: Size,
    pub spacing: UFDRNum,
}

impl Default for ColourManipulator {
    fn default() -> Self {
        ColourManipulator::builder().build()
    }
}

impl ColourManipulator {
    pub fn builder() -> ColourManipulatorBuilder {
        ColourManipulatorBuilder::default()
    }

    pub fn rgb(&self) -> RGB<u8> {
        self.mutable_colour.into_rgb::<u8>()
    }

    pub fn hcv(&self) -> HCV {
        self.mutable_colour.into_hcv()
    }

    pub fn width(&self) -> UFDRNum {
        self.colour_display.width()
    }

    pub fn set_width(&mut self, width: UFDRNum) {
        let delta = (self.button_width + self.spacing) * 2u64;
        let bar_width = if delta < width {
            width - delta
        } else {
            UFDRNum::ZERO
        };
        let bar_size = Size {
            width: bar_width,
            height: self.bar_size.height,
        };
        self.colour_display.set_width(width);
        self.hue_modifier.set_bar_size(bar_size);
        self.value_modifier.set_bar_size(bar_size);
        self.chroma_modifier.set_bar_size(bar_size);
    }

    fn set_mutable_colour(&mut self, mc: MutableColour) {
        self.mutable_colour = mc;
        self.hue_modifier.set_mutable_colour(mc);
        self.value_modifier.set_mutable_colour(mc);
        self.chroma_modifier.set_mutable_colour(mc);
        self.colour_display.set_colour(&self.mutable_colour);
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        let mc = MutableColour::from(colour.into_rgb::<Prop>());
        self.set_mutable_colour(mc);
    }

    pub fn has_samples(&self) -> bool {
        self.colour_display.has_samples()
    }

    pub fn set_delta_size(&mut self, delta_size: DeltaSize) {
        self.hue_modifier.set_delta_size(delta_size);
        self.value_modifier.set_delta_size(delta_size);
        self.chroma_modifier.set_delta_size(delta_size);
    }

    pub fn set_clamped(&mut self, clamped: bool) {
        self.hue_modifier.set_clamped(clamped);
        self.value_modifier.set_clamped(clamped);
        self.chroma_modifier.set_clamped(clamped);
    }
}

#[derive(Debug, Default)]
pub struct ColourManipulatorBuilder {
    init_rgb: Option<RGB<u8>>,
    clamped: Option<bool>,
    colour_display_size: Option<(UFDRNum, UFDRNum)>,
    pub button_width: Option<UFDRNum>,
    pub bar_height: Option<UFDRNum>,
    pub spacing: Option<UFDRNum>,
}

impl ColourManipulatorBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn init_rgb<L: LightLevel>(&mut self, rgb: RGB<L>) -> &mut Self {
        self.init_rgb = Some(rgb.into_rgb());
        self
    }

    pub fn init_hcv(&mut self, hcv: &HCV) -> &mut Self {
        self.init_rgb = Some(hcv.into_rgb());
        self
    }

    pub fn clamped(&mut self, clamped: bool) -> &mut Self {
        self.clamped = Some(clamped);
        self
    }

    pub fn colour_display_size(&mut self, width: UFDRNum, height: UFDRNum) -> &mut Self {
        self.colour_display_size = Some((width, height));
        self
    }

    pub fn button_width(&mut self, button_width: UFDRNum) -> &mut Self {
        self.button_width = Some(button_width);
        self
    }

    pub fn bar_height(&mut self, bar_height: UFDRNum) -> &mut Self {
        self.bar_height = Some(bar_height);
        self
    }

    pub fn spacing(&mut self, spacing: UFDRNum) -> &mut Self {
        self.spacing = Some(spacing);
        self
    }

    pub fn build(&self) -> ColourManipulator {
        let colour_display = if let Some((width, height)) = self.colour_display_size {
            ColouredBlock::builder().size(width, height).build()
        } else {
            ColouredBlock::builder()
                .size(360.0.into(), 140.0.into())
                .build()
        };
        let clamped = self.clamped.unwrap_or_default();
        let button_width = self.button_width.unwrap_or_else(|| 28.0.into());
        let spacing = self.spacing.unwrap_or_else(|| 4.0.into());
        let delta = (button_width + spacing) * 2u64;
        let width = colour_display.width();
        let bar_width = if delta < width {
            width - delta
        } else {
            UFDRNum::ZERO
        };
        let bar_height = self.bar_height.unwrap_or_else(|| 24.0.into());
        let bar_size = Size {
            width: bar_width,
            height: bar_height,
        };
        let mutable_colour = MutableColour::default();

        let mut hue_modifier = AttributeModifier::<HueCAD>::default();
        hue_modifier.button_width = button_width;
        hue_modifier.spacing = spacing;
        let mut value_modifier = AttributeModifier::<ValueCAD>::default();
        value_modifier.button_width = button_width;
        value_modifier.spacing = spacing;
        let mut chroma_modifier = AttributeModifier::<ChromaCAD>::default();
        chroma_modifier.button_width = button_width;
        chroma_modifier.spacing = spacing;

        let mut manip = ColourManipulator {
            mutable_colour,
            hue_modifier,
            value_modifier,
            chroma_modifier,
            colour_display,
            button_width,
            bar_size,
            spacing,
        };
        let init_rgb = if let Some(rgb) = self.init_rgb {
            rgb
        } else {
            RGB::<u8>::MEDIUM_GREY
        };
        manip.set_colour(&init_rgb);
        manip.set_clamped(clamped);
        manip.set_width(width);
        manip
    }
}
