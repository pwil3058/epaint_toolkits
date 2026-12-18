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

use crate::ColouredBlock;

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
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
    pub colour_display: ColouredBlock,
    set_scalar_policy: SetScalarPolicy,
    rotation_policy: SetHuePolicy,
    delta_size: DeltaSize,
    saved_hue: Hue,
    pub side_panel_width: UFDRNum,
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
        self.side_panel_width * 2u64 + self.spacing * 2u64 + self.colour_display.width()
    }

    pub fn set_width(&mut self, width: UFDRNum) {
        self.colour_display
            .set_width(width - self.side_panel_width * 2u64 - self.spacing * 2u64);
    }

    pub fn half_row_width(&self) -> UFDRNum {
        (self.width() - self.spacing) / 2u64
    }

    pub fn side_button_width(&self) -> UFDRNum {
        self.side_panel_width - self.spacing
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        self.hcv = colour.into_hcv();
        self.colour_display.set_colour(colour)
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
        self.rotation_policy = rotation_policy
    }

    pub fn decr_chroma(&mut self) -> bool {
        debug_assert!(self.hcv.is_valid());
        if let Some(hue) = self.hcv.hue() {
            self.saved_hue = hue
        };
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
            self.saved_hue = hue
        };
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
            self.saved_hue = hue
        };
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
            self.set_colour(&hcv);
            true
        } else {
            false
        }
    }

    pub fn rotate_anti_clockwise(&mut self) -> bool {
        let angle = self.delta_size.for_hue();
        if let Some(hcv) = self.hcv.try_rotated(angle, self.rotation_policy) {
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
    pub side_panel_width: Option<UFDRNum>,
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

    pub fn side_panel_width(&mut self, side_button_width: UFDRNum) -> &mut Self {
        self.side_panel_width = Some(side_button_width);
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
            ColouredBlock::builder().initial_colour(&hcv).build()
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
        let side_panel_width = if let Some(side_panel_width) = self.side_panel_width {
            side_panel_width
        } else {
            32.0.into()
        };
        let spacing = if let Some(spacing) = self.spacing {
            spacing
        } else {
            4.0.into()
        };
        ColourManipulator {
            hcv,
            colour_display,
            saved_hue,
            set_scalar_policy,
            rotation_policy: self.rotation_policy,
            delta_size: DeltaSize::Normal,
            side_panel_width,
            spacing,
        }
    }
}

// #[cfg(test)]
// mod colour_manipulator_tests;
