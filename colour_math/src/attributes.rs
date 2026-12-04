// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::{
    cmp::Ordering,
    fmt::Debug,
    ops::{Add, Deref, Div, Mul, Sub},
};

use serde::{Deserialize, Serialize};

use crate::fixed_denominator_rational_numbers::{
    AsProportion, FromProp, IntoProp, NumberConstants, Prop, UFDRNum,
    debug::{AbsDiff, PropDiff},
};

use crate::HueConstants;
use crate::new_hue::*;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Chroma {
    Shade(Prop),
    Tint(Prop),
    Neither(Prop),
}

impl Deref for Chroma {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        use Chroma::*;
        match self {
            Shade(proportion) | Tint(proportion) | Neither(proportion) => &proportion,
        }
    }
}

impl Chroma {
    pub const ZERO: Self = Self::Neither(Prop::ZERO);
    pub const ONE: Self = Self::Neither(Prop::ONE);

    pub fn is_zero(self) -> bool {
        self.into_prop() == Prop::ZERO
    }

    pub fn is_shade(self) -> bool {
        matches!(self, Chroma::Shade(_))
    }

    pub fn is_tint(self) -> bool {
        matches!(self, Chroma::Tint(_))
    }

    pub fn is_neither(self) -> bool {
        matches!(self, Chroma::Neither(_))
    }

    pub fn is_superficially_valid(self) -> bool {
        match self {
            Chroma::Neither(c_prop) => c_prop == Prop::ZERO || c_prop == Prop::ONE,
            Chroma::Shade(c_prop) | Chroma::Tint(c_prop) => {
                c_prop > Prop::ZERO && c_prop < Prop::ONE
            }
        }
    }

    pub fn is_valid_re(self, hue: Hue, sum: UFDRNum) -> bool {
        debug_assert!(sum.is_valid_sum());
        match self {
            Chroma::ZERO => false,
            Chroma::ONE => sum == hue.sum_for_max_chroma(),
            Chroma::Neither(_) => panic!("illegal chroma value"),
            Chroma::Shade(c_prop) => {
                c_prop > Prop::ZERO && c_prop < Prop::ONE && sum < hue.sum_for_max_chroma()
            }
            Chroma::Tint(c_prop) => {
                c_prop > Prop::ZERO && c_prop < Prop::ONE && sum > hue.sum_for_max_chroma()
            }
        }
    }

    pub fn abs_diff(&self, other: &Self) -> Prop {
        self.into_prop().abs_diff(&other.into_prop())
    }
}

impl IntoProp for Chroma {
    fn into_prop(self) -> Prop {
        *self
    }
}

impl Default for Chroma {
    fn default() -> Self {
        Self::ZERO
    }
}

impl From<(Prop, Param, UFDRNum)> for Chroma {
    fn from((prop, param, sum): (Prop, Param, UFDRNum)) -> Self {
        debug_assert!(sum.is_valid_sum());
        match prop {
            Prop::ZERO => Chroma::ZERO,
            Prop::ONE => Chroma::ONE,
            prop => match sum.cmp(&(UFDRNum::ONE + *param)) {
                Ordering::Greater => Self::Tint(prop),
                Ordering::Less => Self::Shade(prop),
                Ordering::Equal => Self::Neither(prop),
            },
        }
    }
}

impl From<(Prop, Hue, UFDRNum)> for Chroma {
    fn from((prop, hue, sum): (Prop, Hue, UFDRNum)) -> Self {
        debug_assert!(sum.is_valid_sum());
        match prop {
            Prop::ZERO => Chroma::ZERO,
            Prop::ONE => Chroma::ONE,
            prop => match sum.cmp(&hue.sum_for_max_chroma()) {
                Ordering::Greater => Self::Tint(prop),
                Ordering::Less => Self::Shade(prop),
                Ordering::Equal => Self::Neither(prop),
            },
        }
    }
}

impl PartialOrd for Chroma {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

impl Ord for Chroma {
    fn cmp(&self, rhs: &Self) -> Ordering {
        use Chroma::*;
        match self {
            Shade(proportion) => match rhs {
                Shade(other_proportion) => proportion.cmp(other_proportion),
                _ => Ordering::Less,
            },
            Tint(proportion) => match rhs {
                Tint(other_proportion) => proportion.cmp(other_proportion),
                Shade(_) => Ordering::Greater,
                Neither(_) => Ordering::Less,
            },
            Neither(proportion) => match rhs {
                Neither(other_proportion) => proportion.cmp(other_proportion),
                _ => Ordering::Greater,
            },
        }
    }
}

impl PropDiff for Chroma {
    fn prop_diff(&self, other: &Self) -> Option<Prop> {
        use Chroma::*;
        match self {
            Shade(my_prop) => match other {
                Shade(other_prop) => my_prop.prop_diff(other_prop),
                _ => None,
            },
            Tint(my_prop) => match other {
                Tint(other_prop) => my_prop.prop_diff(other_prop),
                _ => None,
            },
            Neither(my_prop) => match other {
                Neither(other_prop) => my_prop.prop_diff(other_prop),
                _ => None,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Greyness {
    Shade(Prop),
    Tint(Prop),
    Neither(Prop),
}

impl Deref for Greyness {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        use Greyness::*;
        match self {
            Shade(proportion) | Tint(proportion) | Neither(proportion) => &proportion,
        }
    }
}

impl Greyness {
    pub const ZERO: Self = Self::Neither(Prop::ZERO);
    pub const ONE: Self = Self::Neither(Prop::ONE);

    pub fn is_shade(self) -> bool {
        matches!(self, Greyness::Shade(_))
    }

    pub fn is_tint(self) -> bool {
        matches!(self, Greyness::Tint(_))
    }

    pub fn is_neither(self) -> bool {
        matches!(self, Greyness::Neither(_))
    }

    pub fn is_zero(&self) -> bool {
        self.into_prop() == Prop::ZERO
    }

    pub fn abs_diff(&self, other: &Self) -> Prop {
        self.into_prop().abs_diff(&other.into_prop())
    }
}

impl IntoProp for Greyness {
    fn into_prop(self) -> Prop {
        *self
    }
}

impl Default for Greyness {
    fn default() -> Self {
        Self::ZERO
    }
}

impl PartialOrd for Greyness {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

impl Ord for Greyness {
    fn cmp(&self, rhs: &Self) -> Ordering {
        use Greyness::*;
        match self {
            Shade(proportion) => match rhs {
                Shade(other_proportion) => proportion.cmp(other_proportion),
                _ => Ordering::Less,
            },
            Tint(proportion) => match rhs {
                Tint(other_proportion) => proportion.cmp(other_proportion),
                Shade(_) => Ordering::Greater,
                Neither(_) => Ordering::Less,
            },
            Neither(proportion) => match rhs {
                Neither(other_proportion) => proportion.cmp(other_proportion),
                _ => Ordering::Greater,
            },
        }
    }
}

impl PropDiff for Greyness {
    fn prop_diff(&self, other: &Self) -> Option<Prop> {
        use Greyness::*;
        match self {
            Shade(my_prop) => match other {
                Shade(other_prop) => my_prop.prop_diff(other_prop),
                _ => None,
            },
            Tint(my_prop) => match other {
                Tint(other_prop) => my_prop.prop_diff(other_prop),
                _ => None,
            },
            Neither(my_prop) => match other {
                Neither(other_prop) => my_prop.prop_diff(other_prop),
                _ => None,
            },
        }
    }
}

impl From<Chroma> for Greyness {
    fn from(chroma: Chroma) -> Self {
        match chroma {
            Chroma::Shade(prop) => Greyness::Shade(Prop::ONE - prop),
            Chroma::Tint(prop) => Greyness::Tint(Prop::ONE - prop),
            Chroma::Neither(prop) => Greyness::Neither(Prop::ONE - prop),
        }
    }
}

#[derive(
    Serialize, Deserialize, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, Default, Debug,
)]
pub struct Warmth(pub(crate) Prop);

impl Deref for Warmth {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.0
    }
}

impl Warmth {
    pub const ZERO: Self = Self(Prop::ZERO);

    pub const ONE_SIXTH: Self = Self(Prop(u64::MAX / 6));

    pub const ONE_THIRD: Self = Self(Prop(u64::MAX / 3));

    pub const HALF: Self = Self(Prop::HALF);

    pub const TWO_THIRDS: Self = Self(Prop(u64::MAX / 3 * 2));

    pub const FIVE_SIXTHS: Self = Self(Prop(u64::MAX / 6 * 5));

    pub const ONE: Self = Self(Prop::ONE);

    pub fn calculate_monochrome(value: Value) -> Self {
        Self((Prop::ONE - value.into_prop()) / 2_u32)
    }

    pub fn abs_diff(&self, other: &Self) -> Warmth {
        Self(self.into_prop().abs_diff(&other.into_prop()))
    }
}

impl HueConstants for Warmth {
    const RED: Self = Warmth::ONE;
    const GREEN: Self = Warmth::ONE_THIRD;
    const BLUE: Self = Warmth::ONE_THIRD;
    const CYAN: Self = Warmth::ZERO;
    const YELLOW: Self = Warmth::TWO_THIRDS;
    const MAGENTA: Self = Warmth::TWO_THIRDS;
    const RED_MAGENTA: Self = Warmth::FIVE_SIXTHS;
    const RED_YELLOW: Self = Warmth::FIVE_SIXTHS;
    const GREEN_YELLOW: Self = Warmth::HALF;
    const GREEN_CYAN: Self = Warmth::ONE_SIXTH;
    const BLUE_CYAN: Self = Warmth::ONE_SIXTH;
    const BLUE_MAGENTA: Self = Warmth::HALF;
}

impl Mul<Prop> for Warmth {
    type Output = Self;

    fn mul(self, rhs: Prop) -> Self::Output {
        Self(*self * rhs)
    }
}

impl Sub for Warmth {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        debug_assert!(rhs <= self);
        Self(*self - *rhs)
    }
}

impl Add for Warmth {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        debug_assert!(Self::ONE.0 - self.0 >= rhs.0);
        Self((*self + *rhs).into_prop())
    }
}

impl PropDiff for Warmth {
    fn prop_diff(&self, other: &Self) -> Option<Prop> {
        Some(self.abs_diff(other).into_prop())
    }
}

impl FromProp for Warmth {
    fn from_prop(prop: Prop) -> Self {
        Self(prop)
    }
}

impl IntoProp for Warmth {
    fn into_prop(self) -> Prop {
        *self
    }
}

#[derive(
    Serialize, Deserialize, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, Default, Debug,
)]
pub struct Value(pub(crate) Prop);

impl Deref for Value {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.0
    }
}

impl Value {
    pub const ZERO: Self = Self(Prop::ZERO);
    pub const ONE: Self = Self(Prop::ONE);

    pub fn abs_diff(&self, other: &Self) -> Value {
        Self(self.0.abs_diff(&other.0))
    }
}

impl PropDiff for Value {
    fn prop_diff(&self, other: &Self) -> Option<Prop> {
        Some(self.abs_diff(other).into_prop())
    }
}

impl Div<i32> for Value {
    type Output = Value;

    fn div(self, rhs: i32) -> Self {
        debug_assert!(rhs >= 0);
        Self(self.0 / rhs as u64)
    }
}

impl Mul<i32> for Value {
    type Output = UFDRNum;

    fn mul(self, rhs: i32) -> UFDRNum {
        debug_assert!(rhs >= 0);
        UFDRNum::from(self.0 * rhs)
    }
}

impl From<UFDRNum> for Value {
    fn from(num: UFDRNum) -> Self {
        Self(num.into_prop())
    }
}

impl IntoProp for Value {
    fn into_prop(self) -> Prop {
        self.0
    }
}

impl FromProp for Value {
    fn from_prop(prop: Prop) -> Self {
        Self(prop)
    }
}

/// Scalar attributes are those that can be placed on a hue wheel.
/// i.e. they can be given a value between 0 and 1 (`Prop`) and their value is partially
/// dependent on a colur's `Hue`.
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, Clone, Copy)]
pub enum ScalarAttributeType {
    Chroma,
    Greyness,
    Value,
    Warmth,
}

impl std::fmt::Display for ScalarAttributeType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            ScalarAttributeType::Chroma => write!(f, "Chroma"),
            ScalarAttributeType::Greyness => write!(f, "Greyness"),
            ScalarAttributeType::Value => write!(f, "Value"),
            ScalarAttributeType::Warmth => write!(f, "Warmth"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ScalarAttribute {
    Chroma(Chroma),
    Greyness(Greyness),
    Value(Value),
    Warmth(Warmth),
}

impl IntoProp for ScalarAttribute {
    fn into_prop(self) -> Prop {
        match self {
            ScalarAttribute::Chroma(chroma) => chroma.into_prop(),
            ScalarAttribute::Greyness(greyness) => greyness.into_prop(),
            ScalarAttribute::Value(value) => value.into_prop(),
            ScalarAttribute::Warmth(warmth) => warmth.into_prop(),
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Family {
    Reds,
    Greens,
    Blues,
    Cyans,
    Yellows,
    Magentas,
}
