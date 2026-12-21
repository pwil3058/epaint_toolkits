// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crate::debug::ApproxEq;
use crate::{Angle, HCV, IntoHCV, IntoRGB, LightLevel, RGB, Sextant};
use crate::{MutableColour, Outcome, fixed_denominator_rational_numbers::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SetScalarPolicy {
    Clamp,
    #[default]
    Accommodate,
    Reject,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SetHuePolicy {
    #[default]
    FavourChroma,
    FavourValue,
}

impl<T: Sized + Copy + PartialEq + ApproxEq + Eq> Outcome<T> {
    pub fn approx_eq(&self, other: &Self, limit: Option<u64>) -> bool {
        match self {
            Outcome::Ok(this) => match other {
                Outcome::Ok(other) => this.approx_eq(other, limit),
                _ => false,
            },
            Outcome::Clamped(this) => match other {
                Outcome::Clamped(other) => this.approx_eq(other, limit),
                _ => false,
            },
            Outcome::Accommodated(this) => match other {
                Outcome::Accommodated(other) => this.approx_eq(other, limit),
                _ => false,
            },
            Outcome::NoChange => other == &Outcome::NoChange,
        }
    }
}

impl<T: Sized + Copy + PartialEq + Eq> Outcome<T> {
    pub fn expect(self, msg: &str) -> T {
        use Outcome::*;
        match self {
            Ok(t) | Clamped(t) | Accommodated(t) => t,
            _ => panic!("{msg}"),
        }
    }

    pub fn unwrap(self) -> T {
        use Outcome::*;
        match self {
            Ok(t) | Clamped(t) | Accommodated(t) => t,
            _ => panic!("attempt to extract content from rejected Outcome"),
        }
    }
}

pub trait ManipulatedColour: Sized + Copy + PartialEq {
    fn lightened(self, delta: Prop) -> Self;
    fn darkened(self, delta: Prop) -> Self;
    fn saturated(self, delta: Prop) -> Self;
    fn greyed(self, delta: Prop) -> Self;
    fn rotated(self, delta_angle: Angle) -> Self;
}

impl ManipulatedColour for HCV {
    fn lightened(self, delta: Prop) -> Self {
        self.into_rgb::<Prop>().lightened(delta).into_hcv()
    }

    fn darkened(self, delta: Prop) -> Self {
        self.into_rgb::<Prop>().darkened(delta).into_hcv()
    }

    fn saturated(self, delta: Prop) -> Self {
        self.into_rgb::<Prop>().saturated(delta).into_hcv()
    }

    fn greyed(self, delta: Prop) -> Self {
        self.into_rgb::<Prop>().greyed(delta).into_hcv()
    }

    fn rotated(self, delta_angle: Angle) -> Self {
        self.into_rgb::<Prop>().rotated(delta_angle).into_hcv()
    }
}

impl<L: LightLevel> ManipulatedColour for RGB<L> {
    fn lightened(self, delta: Prop) -> Self {
        use Outcome::*;
        let mutable_colour: MutableColour = self.into();
        match mutable_colour.incr_value(delta, false) {
            Ok(value) | Clamped(value) | Accommodated(value) => value.into_rgb::<L>(),
            NoChange => self,
        }
    }

    fn darkened(self, delta: Prop) -> Self {
        use Outcome::*;
        let mutable_colour: MutableColour = self.into();
        match mutable_colour.decr_value(delta, false) {
            Ok(value) | Clamped(value) | Accommodated(value) => value.into_rgb::<L>(),
            NoChange => self,
        }
    }

    fn saturated(self, delta: Prop) -> Self {
        use Outcome::*;
        let mutable_colour: MutableColour = self.into();
        match mutable_colour.incr_chroma(delta, false, Sextant::RedGreen) {
            Ok(value) | Clamped(value) | Accommodated(value) => value.into_rgb::<L>(),
            NoChange => self,
        }
    }

    fn greyed(self, delta: Prop) -> Self {
        use Outcome::*;
        let mutable_colour: MutableColour = self.into();
        match mutable_colour.decr_chroma(delta, false) {
            Ok(value) | Clamped(value) | Accommodated(value) => value.into_rgb::<L>(),
            NoChange => self,
        }
    }

    fn rotated(self, delta_angle: Angle) -> Self {
        use Outcome::*;
        let mutable_colour: MutableColour = self.into();
        match mutable_colour.rotate(delta_angle, false) {
            Ok(value) | Clamped(value) | Accommodated(value) => value.into_rgb::<L>(),
            NoChange => self,
        }
    }
}
