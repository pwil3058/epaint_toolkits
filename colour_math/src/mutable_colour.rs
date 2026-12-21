// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crate::{
    Angle, Chroma, Colour, ColourAttributes, HCV, Hue, IntoHCV, IntoRGB, LightLevel,
    OrderedTriplet, Param, RGB, Sextant, fixed_denominator_rational_numbers::*,
    ordered_triplet::Outcome,
};

impl<T> Outcome<T> {
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Outcome<U> {
        match self {
            Outcome::NoChange => Outcome::NoChange,
            Outcome::Ok(v) => Outcome::Ok(f(v)),
            Outcome::Accommodated(v) => Outcome::Accommodated(f(v)),
            Outcome::Clamped(v) => Outcome::Clamped(f(v)),
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct MutableColour {
    pub sextant: Sextant,
    pub ordered_triplet: OrderedTriplet,
}

impl<L: LightLevel> From<RGB<L>> for MutableColour {
    fn from(rgb: RGB<L>) -> Self {
        Self {
            sextant: Sextant::try_from(rgb).unwrap_or_default(),
            ordered_triplet: OrderedTriplet::from(rgb),
        }
    }
}

impl From<HCV> for MutableColour {
    fn from(hcv: HCV) -> Self {
        Self::from(hcv.into_rgb::<Prop>())
    }
}

impl IntoRGB for MutableColour {
    fn into_rgb<L: LightLevel>(self) -> RGB<L> {
        self.ordered_triplet
            .to_rgb_ordered_triplet(self.sextant)
            .into_rgb()
    }
}

impl IntoHCV for MutableColour {
    fn into_hcv(self) -> crate::HCV {
        self.into_rgb::<Prop>().into_hcv()
    }
}

impl ColourAttributes for MutableColour {
    fn chroma(&self) -> Chroma {
        self.ordered_triplet.chroma().unwrap_or(Chroma::ZERO)
    }

    fn chroma_prop(&self) -> Prop {
        self.ordered_triplet.chroma_prop()
    }

    fn family(&self) -> Option<crate::Family> {
        self.into_rgb::<Prop>().family()
    }

    fn hue(&self) -> Option<Hue> {
        let c_prop = self.ordered_triplet.chroma_prop();
        if c_prop == Prop::ZERO {
            None
        } else {
            let param = Param(
                ((self.ordered_triplet.second() - self.ordered_triplet.third()) / c_prop)
                    .into_prop(),
            );
            Some(Hue {
                sextant: self.sextant,
                param,
            })
        }
    }

    fn sum(&self) -> UFDRNum {
        self.ordered_triplet.sum()
    }

    fn warmth(&self) -> crate::Warmth {
        self.into_rgb::<Prop>().warmth()
    }

    fn scalar_attribute_rgb<T: LightLevel>(&self, attr: crate::ScalarAttributeType) -> RGB<T> {
        self.into_rgb::<Prop>().scalar_attribute_rgb(attr)
    }
}

impl Colour for MutableColour {}

impl MutableColour {
    pub fn is_grey(&self) -> bool {
        self.ordered_triplet.is_grey()
    }

    pub fn incr_value(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        let sextant = self.sextant;
        self.ordered_triplet
            .incr_value(delta, clamp)
            .map(|ordered_triplet| Self {
                sextant,
                ordered_triplet,
            })
    }

    pub fn decr_value(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        let sextant = self.sextant;
        self.ordered_triplet
            .decr_value(delta, clamp)
            .map(|ordered_triplet| Self {
                sextant,
                ordered_triplet,
            })
    }

    pub fn incr_chroma(
        &self,
        delta: Prop,
        clamp: bool,
        fallback_sextant: Sextant,
    ) -> Outcome<Self> {
        let sextant = if self.is_grey() {
            fallback_sextant
        } else {
            self.sextant
        };
        self.ordered_triplet
            .incr_chroma(delta, clamp)
            .map(|ordered_triplet| Self {
                sextant,
                ordered_triplet,
            })
    }

    pub fn decr_chroma(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        let sextant = self.sextant;
        self.ordered_triplet
            .decr_chroma(delta, clamp)
            .map(|ordered_triplet| Self {
                sextant,
                ordered_triplet,
            })
    }

    pub fn rotate(&self, delta_angle: Angle, clamp: bool) -> Outcome<Self> {
        let c_prop = self.ordered_triplet.chroma_prop();
        if c_prop == Prop::ZERO || delta_angle == Angle::ZERO {
            return Outcome::NoChange;
        }

        let param = Param(
            ((self.ordered_triplet.second() - self.ordered_triplet.third()) / c_prop).into_prop(),
        );
        let hue = Hue {
            sextant: self.sextant,
            param,
        };
        let new_hue = Hue::from(hue.angle() + delta_angle);
        let sextant = new_hue.sextant;
        let new_h = *new_hue.param;
        let sum = self.ordered_triplet.sum();

        let min_sum = c_prop * new_h + c_prop;
        let max_third = c_prop.complement();
        let max_sum = max_third * 3u8 + min_sum;

        if sum < min_sum {
            if clamp {
                let new_c = (sum / (Prop::ONE + new_h)).into_prop();
                let second = (new_c * new_h).into_prop();
                Outcome::Clamped(Self {
                    sextant,
                    ordered_triplet: OrderedTriplet::from([new_c, second, Prop::ZERO]),
                })
            } else {
                let second = (c_prop * new_h).into_prop();
                Outcome::Accommodated(Self {
                    sextant,
                    ordered_triplet: OrderedTriplet::from([c_prop, second, Prop::ZERO]),
                })
            }
        } else if sum > max_sum {
            if clamp {
                let new_c = ((UFDRNum::THREE - sum) / (UFDRNum::TWO - new_h)).into_prop();
                let third = new_c.complement();
                let second = (third + new_c * new_h).into_prop();
                Outcome::Clamped(Self {
                    sextant,
                    ordered_triplet: OrderedTriplet::from([Prop::ONE, second, third]),
                })
            } else {
                let second = (max_third + c_prop * new_h).into_prop();
                Outcome::Accommodated(Self {
                    sextant,
                    ordered_triplet: OrderedTriplet::from([Prop::ONE, second, max_third]),
                })
            }
        } else {
            Outcome::Ok(Self {
                sextant,
                ordered_triplet: OrderedTriplet::from_valid_sum_chroma_param(sum, c_prop, new_h),
            })
        }
    }
}
