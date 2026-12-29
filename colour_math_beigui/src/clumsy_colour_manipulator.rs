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
pub enum ClumsyDeltaSize {
    Small,
    #[default]
    Normal,
    Large,
}

impl ClumsyDeltaSize {
    pub fn for_value(self) -> Prop {
        match self {
            ClumsyDeltaSize::Small => 0.0025.into_prop(),
            ClumsyDeltaSize::Normal => 0.005.into_prop(),
            ClumsyDeltaSize::Large => 0.01.into_prop(),
        }
    }

    pub fn for_chroma(self) -> Prop {
        match self {
            ClumsyDeltaSize::Small => 0.005.into_prop(),
            ClumsyDeltaSize::Normal => 0.01.into_prop(),
            ClumsyDeltaSize::Large => 0.025.into_prop(),
        }
    }

    pub fn for_hue(self) -> Angle {
        match self {
            ClumsyDeltaSize::Small => 1.0.into(),
            ClumsyDeltaSize::Normal => 3.0.into(),
            ClumsyDeltaSize::Large => 10.0.into(),
        }
    }
}

pub const CLUMSY_DECR_LABEL: &'static str = "\u{25C0}";
pub const CLUMS_INCR_LABEL: &'static str = "\u{25B6}";

#[derive(Debug)]
pub struct ClumsyColourManipulator {
    mutable_colour: MutableColour,
    pub hue_cad: HueCAD,
    pub value_cad: ValueCAD,
    pub chroma_cad: ChromaCAD,
    pub colour_display: ColouredBlock,
    delta_size: ClumsyDeltaSize,
    pub button_width: UFDRNum,
    pub bar_height: UFDRNum,
    pub spacing: UFDRNum,
    pub saved_sextant: Sextant,
    pub clamped: bool,
}

impl Default for ClumsyColourManipulator {
    fn default() -> Self {
        ClumsyColourManipulator::builder().build()
    }
}

impl ClumsyColourManipulator {
    pub fn builder() -> ClumsyColourManipulatorBuilder {
        ClumsyColourManipulatorBuilder::default()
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
        self.colour_display.set_width(width);
    }

    pub fn bar_width(&self) -> UFDRNum {
        self.width() - self.button_width * 2u64 - self.spacing * 2u64
    }

    pub fn bar_size(&self) -> Size {
        Size {
            width: self.bar_width(),
            height: self.bar_height,
        }
    }

    fn set_mutable_colour(&mut self, mc: MutableColour) {
        self.mutable_colour = mc;
        self.hue_cad.set_colour(Some(&self.mutable_colour));
        self.value_cad.set_colour(Some(&self.mutable_colour));
        self.chroma_cad.set_colour(Some(&self.mutable_colour));
        self.colour_display.set_colour(&self.mutable_colour);
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        let mc = MutableColour::from(colour.into_rgb::<Prop>());
        if !mc.is_grey() {
            self.saved_sextant = mc.sextant;
        }
        self.set_mutable_colour(mc);
    }

    pub fn has_samples(&self) -> bool {
        self.colour_display.has_samples()
    }

    pub fn clamped(&self) -> bool {
        self.clamped
    }

    pub fn delta_size(&self) -> ClumsyDeltaSize {
        self.delta_size
    }

    pub fn set_delta_size(&mut self, delta_size: ClumsyDeltaSize) {
        self.delta_size = delta_size;
    }

    pub fn set_clamped(&mut self, clamped: bool) {
        self.clamped = clamped
    }

    fn apply_outcome(&mut self, outcome: Outcome<MutableColour>) -> bool {
        match outcome {
            Outcome::Ok(mc) | Outcome::Clamped(mc) | Outcome::Accommodated(mc) => {
                if !mc.is_grey() {
                    self.saved_sextant = mc.sextant;
                }
                self.set_mutable_colour(mc);
                true
            }
            Outcome::NoChange => false,
        }
    }

    pub fn decr_chroma(&mut self) -> bool {
        let outcome = self
            .mutable_colour
            .decr_chroma(self.delta_size.for_chroma(), self.clamped);
        self.apply_outcome(outcome)
    }

    pub fn incr_chroma(&mut self) -> bool {
        let outcome = self.mutable_colour.incr_chroma(
            self.delta_size.for_chroma(),
            self.clamped,
            self.saved_sextant,
        );
        self.apply_outcome(outcome)
    }

    pub fn decr_greyness(&mut self) -> bool {
        self.incr_chroma()
    }

    pub fn incr_greyness(&mut self) -> bool {
        self.decr_chroma()
    }

    pub fn decr_value(&mut self) -> bool {
        let outcome = self
            .mutable_colour
            .decr_value(self.delta_size.for_value(), self.clamped);
        self.apply_outcome(outcome)
    }

    pub fn incr_value(&mut self) -> bool {
        let outcome = self
            .mutable_colour
            .incr_value(self.delta_size.for_value(), self.clamped);
        self.apply_outcome(outcome)
    }

    pub fn rotate_clockwise(&mut self) -> bool {
        let outcome = self
            .mutable_colour
            .rotate(-self.delta_size.for_hue(), self.clamped);
        self.apply_outcome(outcome)
    }

    pub fn rotate_anti_clockwise(&mut self) -> bool {
        let outcome = self
            .mutable_colour
            .rotate(self.delta_size.for_hue(), self.clamped);
        self.apply_outcome(outcome)
    }
}

#[derive(Debug, Default)]
pub struct ClumsyColourManipulatorBuilder {
    init_rgb: Option<RGB<u8>>,
    clamped: Option<bool>,
    colour_display_size: Option<(UFDRNum, UFDRNum)>,
    pub button_width: Option<UFDRNum>,
    pub bar_height: Option<UFDRNum>,
    pub spacing: Option<UFDRNum>,
}

impl ClumsyColourManipulatorBuilder {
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

    pub fn build(&self) -> ClumsyColourManipulator {
        let colour_display = if let Some((width, height)) = self.colour_display_size {
            ColouredBlock::builder().size(width, height).build()
        } else {
            ColouredBlock::builder()
                .size(360.0.into(), 140.0.into())
                .build()
        };
        let clamped = self.clamped.unwrap_or_default();
        let button_width = self.button_width.unwrap_or_else(|| 28.0.into());
        let bar_height = self.bar_height.unwrap_or_else(|| 24.0.into());
        let spacing = self.spacing.unwrap_or_else(|| 4.0.into());
        let mutable_colour = MutableColour::default();

        let mut manip = ClumsyColourManipulator {
            mutable_colour,
            hue_cad: HueCAD::new(),
            value_cad: ValueCAD::new(),
            chroma_cad: ChromaCAD::new(),
            colour_display,
            delta_size: ClumsyDeltaSize::Normal,
            button_width,
            bar_height,
            spacing,
            saved_sextant: Sextant::default(),
            clamped,
        };
        let init_rgb = if let Some(rgb) = self.init_rgb {
            rgb
        } else {
            RGB::<u8>::MEDIUM_GREY
        };
        manip.set_colour(&init_rgb);
        manip
    }
}
