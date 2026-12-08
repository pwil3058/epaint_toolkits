// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.
use std::{cmp::PartialOrd, ops::Sub};

use crate::fixed_denominator_rational_numbers::{AsProportion, IntoProp, Prop};

pub trait AbsDiff {
    fn abs_diff(&self, other: &Self) -> Self;
}

impl<T: Copy + Sized + PartialOrd + Sub<Output = Self>> AbsDiff for T {
    fn abs_diff(&self, other: &Self) -> Self {
        if self > other {
            *self - *other
        } else {
            *other - *self
        }
    }
}

pub trait PropDiff {
    fn prop_diff(&self, _other: &Self) -> Option<Prop>;
}

macro_rules! impl_prop_diff_for_unsigned {
    (u128) => {
        impl PropDiff for u128 {
            fn prop_diff(&self, other: &Self) -> Option<Prop> {
                match self.max(other) {
                    0 => Some(Prop::ZERO),
                    denom => Some(Prop(
                        (self.abs_diff(other) * u64::MAX as u128 / denom) as u64,
                    )),
                }
            }
        }
    };
    ($unsigned:ty) => {
        impl PropDiff for $unsigned {
            fn prop_diff(&self, other: &Self) -> Option<Prop> {
                Some(self.abs_diff(other).into_prop())
            }
        }
    };
}

impl_prop_diff_for_unsigned!(u8);
impl_prop_diff_for_unsigned!(u16);
impl_prop_diff_for_unsigned!(u32);
impl_prop_diff_for_unsigned!(u64);

macro_rules! impl_prop_diff_for_float {
    ($float:ty) => {
        impl PropDiff for $float {
            fn prop_diff(&self, other: &Self) -> Option<Prop> {
                if *self >= 0.0 && *self <= 1.0 && *other >= 0.0 && *other < 1.0 {
                    Some(self.abs_diff(other).into_prop())
                } else {
                    let denom = self.max(*other);
                    if denom == 0.0 {
                        Some(Prop::ZERO)
                    } else {
                        Some(Prop(
                            (self.abs_diff(other) * u64::MAX as $float / denom) as u64,
                        ))
                    }
                }
            }
        }
    };
}

// impl_prop_diff_for_float!(f32);
impl_prop_diff_for_float!(f64);

pub trait ApproxEq {
    const DEFAULT_MAX_DIFF: Prop = Prop(0x1);

    fn approx_eq(&self, other: &Self, max_diff: Option<u64>) -> bool;
}

impl<T> ApproxEq for T
where
    T: Sized + PropDiff + PartialEq,
{
    const DEFAULT_MAX_DIFF: Prop = Prop(0x1);

    fn approx_eq(&self, other: &Self, max_diff: Option<u64>) -> bool {
        if self.eq(other) {
            true
        } else {
            let max_diff = if let Some(max_diff) = max_diff {
                Prop(max_diff)
            } else {
                Self::DEFAULT_MAX_DIFF
            };
            match self.prop_diff(other) {
                None => false,
                Some(prop_diff) => prop_diff <= max_diff,
            }
        }
    }
}

impl<T> ApproxEq for Option<T>
where
    T: Sized + PropDiff + PartialEq + ApproxEq,
{
    fn approx_eq(&self, other: &Self, max_diff: Option<u64>) -> bool {
        match self {
            Some(t) => match other {
                Some(o) => t.approx_eq(o, max_diff),
                None => other.is_none(),
            },
            None => other.is_none(),
        }
    }
}

impl<T, E> ApproxEq for Result<T, E>
where
    T: Sized + PropDiff + PartialEq + ApproxEq,
    E: Sized + PropDiff + PartialEq + ApproxEq,
{
    fn approx_eq(&self, other: &Self, max_diff: Option<u64>) -> bool {
        match self {
            Ok(t) => match other {
                Ok(o) => t.approx_eq(o, max_diff),
                Err(_) => false,
            },
            Err(t) => match other {
                Ok(_) => false,
                Err(o) => t.approx_eq(o, max_diff),
            },
        }
    }
}

impl<T: ApproxEq> ApproxEq for [T; 3] {
    fn approx_eq(&self, other: &Self, max_diff: Option<u64>) -> bool {
        self.into_iter()
            .zip(other.into_iter())
            .all(|(l, r)| l.approx_eq(&r, max_diff))
    }
}
