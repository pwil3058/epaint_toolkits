// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::*;
use colour_math::{
    Colour, ColourAttributes, HueConstants, LightLevel,
    angle::Angle,
    fixed_denominator_rational_numbers::UFDRNum,
    hcv::HCV,
    manipulate::{ManipulatedColour, Outcome, SetHuePolicy, SetScalarPolicy},
    new_hue::Hue,
    rgb::{IntoRGB, RGB},
};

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
            DeltaSize::Small => 0.0025.into_prop(),
            DeltaSize::Normal => 0.005.into_prop(),
            DeltaSize::Large => 0.01.into_prop(),
        }
    }

    pub fn for_hue(self) -> Angle {
        match self {
            DeltaSize::Small => 0.5.into(),
            DeltaSize::Normal => 1.0.into(),
            DeltaSize::Large => 5.0.into(),
        }
    }
}

#[derive(Debug)]
pub struct ColourManipulator {
    hcv: HCV,
    pub hue_cad: HueCAD,
    pub value_cad: ValueCAD,
    pub chroma_cad: ChromaCAD,
    pub colour_display: ColouredBlock,
    set_scalar_policy: SetScalarPolicy,
    rotation_policy: SetHuePolicy,
    delta_size: DeltaSize,
    saved_hue: Hue,
    pub button_width: UFDRNum,
    pub bar_height: UFDRNum,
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
        self.hcv.into_rgb()
    }

    pub fn hcv(&self) -> HCV {
        self.hcv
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

    pub fn set_colour(&mut self, colour: &impl Colour) {
        self.hcv = colour.into_hcv();
        self.hue_cad.set_colour(Some(&self.hcv));
        self.value_cad.set_colour(Some(&self.hcv));
        self.chroma_cad.set_colour(Some(&self.hcv));
        self.colour_display.set_colour(colour);
    }

    pub fn has_samples(&self) -> bool {
        self.colour_display.has_samples()
    }

    pub fn clamped(&self) -> bool {
        self.set_scalar_policy == SetScalarPolicy::Clamp
    }

    pub fn delta_size(&self) -> DeltaSize {
        self.delta_size
    }

    pub fn set_delta_size(&mut self, delta_size: DeltaSize) {
        self.delta_size = delta_size;
    }

    pub fn set_clamped(&mut self, clamped: bool) {
        if clamped {
            self.set_scalar_policy = SetScalarPolicy::Clamp;
        } else {
            self.set_scalar_policy = SetScalarPolicy::Accommodate;
        }
    }

    pub fn rotation_policy(&self) -> SetHuePolicy {
        self.rotation_policy
    }

    pub fn set_rotation_policy(&mut self, rotation_policy: SetHuePolicy) {
        self.rotation_policy = rotation_policy;
    }

    pub fn decr_chroma(&mut self) -> bool {
        debug_assert!(self.hcv.is_valid());
        if let Some(hue) = self.hcv.hue() {
            self.saved_hue = hue;
        }
        let delta = self.delta_size.for_chroma();
        match self.hcv.try_decr_chroma_prop(delta, self.set_scalar_policy) {
            Outcome::Ok(hcv) | Outcome::Clamped(hcv) | Outcome::Accommodated(hcv) => {
                self.set_colour(&hcv);
                true
            }
            _ => false,
        }
    }

    pub fn incr_chroma(&mut self) -> bool {
        debug_assert!(self.hcv.is_valid());
        let delta = self.delta_size.for_chroma();
        match self
            .hcv
            .try_incr_chroma_prop(delta, self.set_scalar_policy, self.saved_hue)
        {
            Outcome::Ok(hcv) | Outcome::Clamped(hcv) | Outcome::Accommodated(hcv) => {
                self.set_colour(&hcv);
                true
            }
            _ => false,
        }
    }

    pub fn decr_value(&mut self) -> bool {
        if let Some(hue) = self.hcv.hue() {
            self.saved_hue = hue;
        }
        debug_assert!(self.hcv.is_valid());
        let delta = self.delta_size.for_value();
        match self.hcv.try_decr_value(delta, self.set_scalar_policy) {
            Outcome::Ok(hcv) | Outcome::Clamped(hcv) | Outcome::Accommodated(hcv) => {
                self.set_colour(&hcv);
                true
            }
            _ => false,
        }
    }

    pub fn incr_value(&mut self) -> bool {
        if let Some(hue) = self.hcv.hue() {
            self.saved_hue = hue;
        }
        debug_assert!(self.hcv.is_valid());
        let delta = self.delta_size.for_value();
        match self.hcv.try_incr_value(delta, self.set_scalar_policy) {
            Outcome::Ok(hcv) | Outcome::Clamped(hcv) | Outcome::Accommodated(hcv) => {
                self.set_colour(&hcv);
                true
            }
            _ => false,
        }
    }

    pub fn rotate_clockwise(&mut self) -> bool {
        let angle = self.delta_size.for_hue();
        if let Some(hcv) = self.hcv.try_rotated(-angle, self.rotation_policy) {
            println!("clockwise: {angle:?}");
            self.set_colour(&hcv);
            true
        } else {
            false
        }
    }

    pub fn rotate_anti_clockwise(&mut self) -> bool {
        let angle = self.delta_size.for_hue();
        if let Some(hcv) = self.hcv.try_rotated(angle, self.rotation_policy) {
            println!("anti-clockwise: {angle:?}");
            self.set_colour(&hcv);
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Default)]
pub struct ColourManipulatorBuilder {
    init_hcv: Option<HCV>,
    clamped: Option<bool>,
    rotation_policy: SetHuePolicy,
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
        self.init_hcv = Some(rgb.into());
        self
    }

    pub fn init_hcv(&mut self, hcv: &HCV) -> &mut Self {
        self.init_hcv = Some(*hcv);
        self
    }

    pub fn clamped(&mut self, clamped: bool) -> &mut Self {
        self.clamped = Some(clamped);
        self
    }

    pub fn rotation_policy(&mut self, rotation_policy: SetHuePolicy) -> &mut Self {
        self.rotation_policy = rotation_policy;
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
        let hcv = self.init_hcv.unwrap_or_default();
        let colour_display = if let Some((width, height)) = self.colour_display_size {
            ColouredBlock::builder()
                .size(width, height)
                .initial_colour(&hcv)
                .build()
        } else {
            ColouredBlock::builder()
                .size(360.0.into(), 140.0.into())
                .initial_colour(&hcv)
                .build()
        };
        let saved_hue = if let Some(hue) = hcv.hue() {
            hue
        } else {
            Hue::RED
        };
        let set_scalar_policy = if let Some(clamped) = self.clamped {
            if clamped {
                SetScalarPolicy::Clamp
            } else {
                SetScalarPolicy::Accommodate
            }
        } else {
            SetScalarPolicy::default()
        };
        let button_width = self.button_width.unwrap_or_else(|| 28.0.into());
        let bar_height = self.bar_height.unwrap_or_else(|| 24.0.into());
        let spacing = self.spacing.unwrap_or_else(|| 4.0.into());

        let mut manip = ColourManipulator {
            hcv,
            hue_cad: HueCAD::new(),
            value_cad: ValueCAD::new(),
            chroma_cad: ChromaCAD::new(),
            colour_display,
            saved_hue,
            set_scalar_policy,
            rotation_policy: self.rotation_policy,
            delta_size: DeltaSize::Normal,
            button_width,
            bar_height,
            spacing,
        };
        manip.set_colour(&hcv);
        manip
    }
}
