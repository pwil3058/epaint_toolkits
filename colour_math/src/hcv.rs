// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.
use std::{
    convert::TryFrom,
    ops::{Add, Sub},
};

use serde::{Deserialize, Serialize};

use crate::{
    OrderedTriplet,
    fixed_denominator_rational_numbers::{AsProportion, IntoProp, NumberConstants, Prop, UFDRNum},
};

use crate::{
    Angle,
    Colour,
    ColourAttributes,
    FromProps,
    HueConstants,
    IntoProps,
    LightLevel,
    RGBConstants,
    ScalarAttributeType,
    attributes::{Chroma, Family, Value, Warmth},
    new_hue::*,
    // hue::{
    //     ColourModificationHelpers, Hue, HueBasics, HueIfce, OrderedTriplets, SumChromaCompatibility,
    // },
    rgb::{IntoRGB, RGB},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct HCV {
    pub hue: Option<Hue>,
    pub chroma: Chroma,
    pub sum: UFDRNum,
}

impl HCV {
    // pub fn try_new(hue_data: Option<(Hue, Prop)>, sum: UFDRNum) -> Result<Self, Self> {
    //     debug_assert!(sum.is_valid_sum());
    //     if let Some((hue, c_prop)) = hue_data {
    //         debug_assert!(hue.sum_in_chroma_prop_range(sum, c_prop) || c_prop == Prop::ZERO);
    //         match hue.try_rgb_ordered_triplet(sum, c_prop) {
    //             Some(result) => match result {
    //                 Ok(_) => Ok(Self {
    //                     hue: Some(hue),
    //                     c_prop,
    //                     sum,
    //                 }),
    //                 Err(triplet) => Err(HCV::from_proportions(triplet)),
    //             },
    //             None => {
    //                 debug_assert!(c_prop == Prop::ZERO && sum % 3u8 == UFDRNum::ZERO);
    //                 Err(Self {
    //                     hue: None,
    //                     c_prop: Prop::ZERO,
    //                     sum,
    //                 })
    //             }
    //         }
    //     } else {
    //         debug_assert!(sum % 3u8 == UFDRNum::ZERO);
    //         Ok(Self {
    //             hue: None,
    //             c_prop: Prop::ZERO,
    //             sum,
    //         })
    //     }
    // }

    pub(crate) fn new_grey_sum(sum: UFDRNum) -> Self {
        debug_assert!(sum % 3u8 == UFDRNum::ZERO);
        Self {
            hue: None,
            chroma: Chroma::ZERO,
            sum,
        }
    }

    pub fn new_grey(value: Value) -> Self {
        Self::new_grey_sum(value * 3)
    }

    pub fn is_grey(&self) -> bool {
        self.chroma == Chroma::ZERO
    }

    pub fn is_valid(&self) -> bool {
        if let Some(hue) = self.hue {
            if let Some((min_sum, max_sum)) = hue.sum_range_for_chroma_prop(*self.chroma) {
                self.sum >= min_sum
                    && self.sum <= max_sum
                    && (self.sum - hue.sum_for_max_chroma() * *self.chroma) % 3u8 == UFDRNum::ZERO
            } else {
                false
            }
        } else {
            self.chroma == Chroma::ZERO
                && self.sum <= UFDRNum::THREE
                && self.sum.0.is_multiple_of(3)
        }
    }

    pub fn sum_range_for_current_chroma(&self) -> (UFDRNum, UFDRNum) {
        if let Some(hue) = self.hue {
            if let Some(range) = hue.sum_range_for_chroma(self.chroma()) {
                range
            } else {
                (UFDRNum::ZERO, UFDRNum::THREE)
            }
        } else {
            (UFDRNum::ZERO, UFDRNum::THREE)
        }
    }

    pub fn sum_range_for_current_chroma_prop(&self) -> (UFDRNum, UFDRNum) {
        if let Some(hue) = self.hue {
            if let Some(range) = hue.sum_range_for_chroma_prop(*self.chroma) {
                range
            } else {
                (UFDRNum::ZERO, UFDRNum::THREE)
            }
        } else {
            (UFDRNum::ZERO, UFDRNum::THREE)
        }
    }

    pub fn max_chroma_prop_for_current_sum(&self) -> Prop {
        if let Some(hue) = self.hue {
            if let Some(max_c_prop) = hue.max_chroma_prop_for_sum(self.sum) {
                max_c_prop
            } else {
                Prop::ZERO
            }
        } else {
            Prop::ZERO
        }
    }
}

const ONE_PT_5: UFDRNum = UFDRNum(u64::MAX as u128 + u64::MAX as u128 / 2);

impl HueConstants for HCV {
    const RED: Self = Self {
        hue: Some(Hue::RED),
        chroma: Chroma::ONE,
        sum: UFDRNum::ONE,
    };

    const GREEN: Self = Self {
        hue: Some(Hue::GREEN),
        chroma: Chroma::ONE,
        sum: UFDRNum::ONE,
    };

    const BLUE: Self = Self {
        hue: Some(Hue::BLUE),
        chroma: Chroma::ONE,
        sum: UFDRNum::ONE,
    };

    const CYAN: Self = Self {
        hue: Some(Hue::CYAN),
        chroma: Chroma::ONE,
        sum: UFDRNum::TWO,
    };

    const MAGENTA: Self = Self {
        hue: Some(Hue::MAGENTA),
        chroma: Chroma::ONE,
        sum: UFDRNum::TWO,
    };

    const YELLOW: Self = Self {
        hue: Some(Hue::YELLOW),
        chroma: Chroma::ONE,
        sum: UFDRNum::TWO,
    };

    const BLUE_CYAN: Self = Self {
        hue: Some(Hue::BLUE_CYAN),
        chroma: Chroma::ONE,
        sum: ONE_PT_5,
    };

    const BLUE_MAGENTA: Self = Self {
        hue: Some(Hue::BLUE_MAGENTA),
        chroma: Chroma::ONE,
        sum: ONE_PT_5,
    };

    const RED_MAGENTA: Self = Self {
        hue: Some(Hue::RED_MAGENTA),
        chroma: Chroma::ONE,
        sum: ONE_PT_5,
    };

    const RED_YELLOW: Self = Self {
        hue: Some(Hue::RED_YELLOW),
        chroma: Chroma::ONE,
        sum: ONE_PT_5,
    };

    const GREEN_YELLOW: Self = Self {
        hue: Some(Hue::GREEN_YELLOW),
        chroma: Chroma::ONE,
        sum: ONE_PT_5,
    };

    const GREEN_CYAN: Self = Self {
        hue: Some(Hue::GREEN_CYAN),
        chroma: Chroma::ONE,
        sum: ONE_PT_5,
    };
}

impl RGBConstants for HCV {
    const WHITE: Self = Self {
        hue: None,
        chroma: Chroma::ZERO,
        sum: UFDRNum::THREE,
    };

    const LIGHT_GREY: Self = Self {
        hue: None,
        chroma: Chroma::ZERO,
        sum: UFDRNum(u64::MAX as u128 / 4 * 3),
    };

    const MEDIUM_GREY: Self = Self {
        hue: None,
        chroma: Chroma::ZERO,
        sum: UFDRNum(u64::MAX as u128 + u64::MAX as u128 / 6 * 3),
    };

    const DARK_GREY: Self = Self {
        hue: None,
        chroma: Chroma::ZERO,
        sum: UFDRNum(u64::MAX as u128 * 2 + u64::MAX as u128 / 12 * 3),
    };

    const BLACK: Self = Self {
        hue: None,
        chroma: Chroma::ZERO,
        sum: UFDRNum::ZERO,
    };
}

pub trait IntoHCV: Sized + Copy {
    fn into_hcv(self) -> HCV;
}

pub trait HCVFrom<T> {
    fn hcv_from(arg: T) -> HCV;
}

impl<T: IntoHCV> HCVFrom<T> for HCV {
    fn hcv_from(arg: T) -> HCV {
        T::into_hcv(arg)
    }
}

impl IntoHCV for HCV {
    fn into_hcv(self) -> HCV {
        self
    }
}
impl IntoHCV for [Prop; 3] {
    fn into_hcv(self) -> HCV {
        HCV::from_proportions(self)
    }
}

impl<L: LightLevel> IntoHCV for RGB<L> {
    fn into_hcv(self) -> HCV {
        self.into_proportions().into_hcv()
    }
}

impl<L: LightLevel> From<RGB<L>> for HCV {
    fn from(rgb: RGB<L>) -> Self {
        Self::from_proportions(rgb.into_proportions())
    }
}

impl IntoRGB for HCV {
    fn into_rgb<L: LightLevel>(self) -> RGB<L> {
        self.into_proportions().into_rgb::<L>()
    }
}

impl ColourAttributes for HCV {
    fn hue(&self) -> Option<Hue> {
        self.hue
    }

    fn hue_angle(&self) -> Option<Angle> {
        self.hue.map(|hue| hue.angle())
    }

    fn family(&self) -> Option<Family> {
        Some(self.hue()?.family())
    }

    fn is_grey(&self) -> bool {
        self.chroma == Chroma::ZERO
    }

    fn chroma(&self) -> Chroma {
        self.chroma
    }

    fn chroma_prop(&self) -> Prop {
        *self.chroma
    }

    fn sum(&self) -> UFDRNum {
        self.sum
    }

    fn warmth(&self) -> Warmth {
        if let Some(hue) = self.hue {
            hue.warmth()
        } else {
            Warmth::HALF
        }
    }

    fn scalar_attribute_rgb<T: LightLevel>(&self, attr: ScalarAttributeType) -> RGB<T> {
        match attr {
            ScalarAttributeType::Chroma => self.into_rgb(),
            ScalarAttributeType::Greyness => self.into_rgb(),
            ScalarAttributeType::Value => RGB::<T>::new_grey(self.value()),
            ScalarAttributeType::Warmth => RGB::<T>::new_warmth_rgb(self.warmth()),
        }
    }
}

impl Colour for HCV {}

impl IntoProps for HCV {
    fn proportions(self) -> impl Iterator<Item = Prop> {
        if let Some(hue) = self.hue {
            OrderedTriplet::try_from((hue.param, self.chroma, self.sum))
                .expect("hcv {self:?} should be valid")
                .to_rgb_ordered_triplet(hue.sextant)
                .into_iter()
        } else {
            let value: Prop = self.sum.div_3_rounded().into_prop();
            [value, value, value].into_iter()
        }
    }
}

impl FromProps for HCV {
    fn from_proportions(props: [Prop; 3]) -> Self {
        let rgb = props.into_rgb::<Prop>();
        if let Ok(hue) = Hue::try_from(rgb) {
            let ordered_triplet = OrderedTriplet::from(rgb);
            Self {
                hue: Some(hue),
                chroma: ordered_triplet.chroma().expect("it's not grey"),
                sum: ordered_triplet.sum(),
            }
        } else {
            // got here because all props were equal
            Self {
                hue: None,
                chroma: Chroma::ZERO,
                sum: props.iter().fold(UFDRNum::ZERO, |sum, p| sum + *p),
            }
        }
    }
}

impl Add<Angle> for HCV {
    type Output = Self;

    fn add(self, angle: Angle) -> Self {
        if let Some(hue) = self.hue {
            use HueResult::*;
            let new_hue = hue + angle;
            match new_hue.adjust_favouring_chroma_prop(self.chroma, self.sum) {
                Hued((c_prop, sum)) => HCV {
                    hue: Some(new_hue),
                    chroma: c_prop,
                    sum,
                },
                Grey((c_prop, sum)) => HCV {
                    hue: None,
                    chroma: c_prop,
                    sum,
                },
            }
        } else {
            self
        }
    }
}

impl Sub<Angle> for HCV {
    type Output = Self;

    fn sub(self, angle: Angle) -> Self {
        if let Some(hue) = self.hue {
            use HueResult::*;
            let new_hue = hue - angle;
            match new_hue.adjust_favouring_chroma_prop(self.chroma, self.sum) {
                Hued((c_prop, sum)) => HCV {
                    hue: Some(new_hue),
                    chroma: c_prop,
                    sum,
                },
                Grey((c_prop, sum)) => HCV {
                    hue: None,
                    chroma: c_prop,
                    sum,
                },
            }
        } else {
            self
        }
    }
}

#[cfg(test)]
mod hcv_tests;
