// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crate::{
    Angle, Hue, IntoRGB, LightLevel, OrderedTriplet, Param, RGB, Sextant,
    fixed_denominator_rational_numbers::*,
    ordered_triplet::Outcome::{self, NoChange},
};

pub struct MutableColour {
    pub sextant: Sextant,
    pub ordered_triplet: OrderedTriplet,
}

impl<L: LightLevel> From<RGB<L>> for MutableColour {
    fn from(value: RGB<L>) -> Self {
        let sextant = if let Ok(sextant) = Sextant::try_from(value) {
            sextant
        } else {
            Sextant::RedGreen
        };
        let ordered_triplet = OrderedTriplet::from(value);

        Self {
            sextant,
            ordered_triplet,
        }
    }
}

impl IntoRGB for MutableColour {
    fn into_rgb<L: LightLevel>(self) -> RGB<L> {
        self.ordered_triplet
            .to_rgb_ordered_triplet(self.sextant)
            .into_rgb()
    }
}

impl MutableColour {
    pub fn incr_value(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        match self.ordered_triplet.incr_value(delta, clamp) {
            Outcome::NoChange => Outcome::NoChange,
            Outcome::Ok(ordered_triplet) => Outcome::Ok(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Accommodated(ordered_triplet) => Outcome::Accommodated(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Clamped(ordered_triplet) => Outcome::Clamped(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
        }
    }

    pub fn decr_value(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        match self.ordered_triplet.decr_value(delta, clamp) {
            Outcome::NoChange => Outcome::NoChange,
            Outcome::Ok(ordered_triplet) => Outcome::Ok(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Accommodated(ordered_triplet) => Outcome::Accommodated(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Clamped(ordered_triplet) => Outcome::Clamped(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
        }
    }

    pub fn incr_chroma(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        match self.ordered_triplet.incr_chroma(delta, clamp) {
            Outcome::NoChange => NoChange,
            Outcome::Ok(ordered_triplet) => Outcome::Ok(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Accommodated(ordered_triplet) => Outcome::Accommodated(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Clamped(ordered_triplet) => Outcome::Clamped(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
        }
    }

    pub fn decr_chroma(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        match self.ordered_triplet.decr_chroma(delta, clamp) {
            Outcome::NoChange => NoChange,
            Outcome::Ok(ordered_triplet) => Outcome::Ok(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Accommodated(ordered_triplet) => Outcome::Accommodated(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
            Outcome::Clamped(ordered_triplet) => Outcome::Clamped(Self {
                sextant: self.sextant,
                ordered_triplet,
            }),
        }
    }

    pub fn rotate(&self, delta_angle: Angle) -> Option<Self> {
        match self.ordered_triplet.chroma_prop() {
            Prop::ZERO => None,
            c_prop => {
                let param = Param(
                    ((self.ordered_triplet.second() - self.ordered_triplet.third()) / c_prop)
                        .into_prop(),
                );
                let hue = Hue {
                    sextant: self.sextant,
                    param,
                };
                let angle = hue.angle();
                let new_angle = angle + delta_angle;
                let new_hue = Hue::from(new_angle);
                let sextant = new_hue.sextant;
                let sum = self.ordered_triplet.sum();
                let ordered_triplet =
                    OrderedTriplet::from_valid_sum_chroma_param(sum, c_prop, *new_hue.param);
                Some(Self {
                    sextant,
                    ordered_triplet,
                })
            }
        }
    }
}
