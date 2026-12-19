// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;

use crate::debug::ApproxEq;
use crate::{
    Angle, Chroma, ColourAttributes, FromProps, HCV, Hue, HueConstants, HueResult, IntoHCV,
    IntoProps, IntoRGB, LightLevel, RGB, Value, ordered_triplet,
};
use crate::{OrderedTriplet, Sextant, fixed_denominator_rational_numbers::*};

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome<T: Sized + Copy + PartialEq> {
    Ok(T),
    Clamped(T),
    Accommodated(T),
    NoChange,
    Rejected,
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
            Outcome::Rejected => other == &Outcome::Rejected,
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

pub trait ManipulatedColour: Sized + Copy + ColourAttributes + PartialEq {
    fn try_incr_value(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self>;
    fn try_decr_value(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self>;
    fn try_incr_chroma_prop(
        self,
        delta: Prop,
        policy: SetScalarPolicy,
        new_hue: Hue,
    ) -> Outcome<Self>;
    fn try_decr_chroma_prop(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self>;
    fn try_rotated(self, angle: Angle, policy: SetHuePolicy) -> Option<Self>;

    fn lightened(self, delta: Prop) -> Self {
        use Outcome::*;
        match self.try_incr_value(delta, SetScalarPolicy::Accommodate) {
            Ok(value) | Clamped(value) | Accommodated(value) => value,
            NoChange | Rejected => self,
        }
    }

    fn darkened(self, delta: Prop) -> Self {
        use Outcome::*;
        match self.try_decr_value(delta, SetScalarPolicy::Accommodate) {
            Ok(value) | Clamped(value) | Accommodated(value) => value,
            NoChange | Rejected => self,
        }
    }

    fn saturated(self, delta: Prop) -> Self {
        use Outcome::*;
        match self.try_incr_chroma_prop(delta, SetScalarPolicy::Accommodate, Hue::RED) {
            Ok(value) | Clamped(value) | Accommodated(value) => value,
            NoChange | Rejected => self,
        }
    }

    fn greyed(self, delta: Prop) -> Self {
        use Outcome::*;
        match self.try_decr_chroma_prop(delta, SetScalarPolicy::Accommodate) {
            Ok(value) | Clamped(value) | Accommodated(value) => value,
            NoChange | Rejected => self,
        }
    }

    fn rotated(self, angle: Angle) -> Self {
        match self.try_rotated(angle, SetHuePolicy::FavourChroma) {
            Some(value) => value,
            None => self,
        }
    }
}

// #[derive(Debug, Default, Clone, Copy, PartialEq)]
// pub struct Manipulatable {
// hue_sextant: Option<Sextant>,
// ordered_triplet: OrderedTriplet,
// }
//
// impl<L: LightLevel> From<RGB<L>> for Manipulatable {
// fn from(rgb: RGB<L>) -> Self {
// let hue_sextant = if let Ok(sextant) = Sextant::try_from(rgb) {
// Some(sextant)
// } else {
// None
// };
// let ordered_triplet = OrderedTriplet::from(rgb);
//
// Self {
// hue_sextant,
// ordered_triplet,
// }
// }
// }
//
// impl IntoRGB for Manipulatable {
// fn into_rgb<L: LightLevel>(self) -> RGB<L> {
// if let Some(sextant) = self.hue_sextant {
// self.ordered_triplet
// .to_rgb_ordered_triplet(sextant)
// .into_rgb::<L>()
// } else {
// self.ordered_triplet
// .to_rgb_ordered_triplet(Sextant::RedGreen)
// .into_rgb::<L>()
// }
// }
// }
//
// impl ManipulatedColour for Manipulatable {
// fn try_decr_value(self, _delta: Prop, _policy: SetScalarPolicy) -> Outcome<Self> {
// if let Some(_sextant) = self.hue_sextant {
// Outcome::NoChange
// } else {
// let new_value = if _delta >= self.ordered_triplet.first() {
// Prop::ZERO
// } else {
// self.ordered_triplet.first() - _delta
// };
// let ordered_triplet = OrderedTriplet::from([new_value, new_value, new_value]);
//
// Outcome::Ok(Self {
// hue_sextant: None,
// ordered_triplet,
// })
// }
// }
//
// fn try_incr_value(self, _delta: Prop, _policy: SetScalarPolicy) -> Outcome<Self> {
// Outcome::NoChange
// }
//
// fn try_decr_chroma_prop(self, _delta: Prop, _policy: SetScalarPolicy) -> Outcome<Self> {
// Outcome::NoChange
// }
//
// fn try_incr_chroma_prop(
// self,
// _delta: Prop,
// _policy: SetScalarPolicy,
// _new_hue: Hue,
// ) -> Outcome<Self> {
// Outcome::NoChange
// }
//
// fn try_rotated(self, _angle: Angle, _policy: SetHuePolicy) -> Option<Self> {
// None
// }
// }

impl ManipulatedColour for HCV {
    /// Try to create an HCV with the same chroma and hue but with the value increased by the
    /// specified amount.
    /// If this is not possible and `policy` is `Clamp` return the nearest
    /// achievable result favouring `Chroma` else if `policy` is `Accommodate` return the
    /// nearest achievable result favouring `Value` else `Reject`. N.B. Clamping/accomodating
    /// may also involve slight `Hue` drift in addition to the `Chroma/Value` compromises.
    fn try_incr_value(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self> {
        use HueResult::*;
        let new_sum = (self.sum + delta * 3u64).min(UFDRNum::THREE);
        if new_sum == self.sum {
            Outcome::NoChange
        } else if let Some(hue) = self.hue() {
            let max_sum = hue
                .max_sum_for_chroma(self.chroma())
                .expect("chroma is non zero");
            match max_sum.cmp(&new_sum) {
                Ordering::Equal | Ordering::Greater => {
                    let hcv = hue
                        .hcv_favouring_chroma(*self.chroma, new_sum)
                        .hued()
                        .expect("new_sum is in valid range");
                    debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                    Outcome::Ok(hcv)
                }
                Ordering::Less => match policy {
                    SetScalarPolicy::Reject => Outcome::Rejected,
                    SetScalarPolicy::Clamp => {
                        if self.sum < max_sum {
                            let hcv = hue
                                .hcv_favouring_chroma(*self.chroma, max_sum)
                                .hued()
                                .expect("max_sum is in valid range");
                            debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                            Outcome::Clamped(hcv)
                        } else {
                            Outcome::NoChange
                        }
                    }
                    SetScalarPolicy::Accommodate => {
                        if self.sum == new_sum {
                            Outcome::NoChange
                        } else {
                            match hue.hcv_favouring_sum(*self.chroma, new_sum) {
                                Hued(hcv) => {
                                    debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                                    Outcome::Accommodated(hcv)
                                }
                                Grey(hcv) => Outcome::Accommodated(hcv),
                            }
                        }
                    }
                },
            }
        } else {
            Outcome::Ok(HCV::new_grey(Value::from(new_sum / 3u64)))
        }
    }

    /// Try to create an HCV with the same chroma and hue but with the value decreased by the
    /// specified amount.
    /// If this is not possible and `policy` is `Clamp` return the nearest
    /// achievable result favouring `Chroma` else if `policy` is `Accommodate` return the
    /// nearest achievable result favouring `Value` else `Reject`. N.B. Clamping/accomodating
    /// may also involve slight `Hue` drift in addition to the `Chroma/Value` compromises.
    fn try_decr_value(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self> {
        use HueResult::*;
        if self.sum == UFDRNum::ZERO {
            return Outcome::NoChange;
        }
        let delta_sum = delta * 3u64;
        let new_sum = if delta_sum >= self.sum {
            UFDRNum::ZERO
        } else {
            self.sum - delta_sum
        };
        if new_sum == self.sum {
            Outcome::NoChange
        } else if let Some(hue) = self.hue() {
            let min_sum = hue
                .min_sum_for_chroma(self.chroma())
                .expect(&format!("chroma {:?} is non zero", self.chroma()));
            match min_sum.cmp(&new_sum) {
                Ordering::Equal | Ordering::Less => {
                    if new_sum == self.sum {
                        Outcome::NoChange
                    } else {
                        let hcv = hue
                            .hcv_favouring_sum(*self.chroma, new_sum)
                            .hued()
                            .expect("new_sum in valid range");
                        debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                        Outcome::Ok(hcv)
                    }
                }
                Ordering::Greater => match policy {
                    SetScalarPolicy::Reject => Outcome::Rejected,
                    SetScalarPolicy::Clamp => {
                        if min_sum == self.sum {
                            Outcome::NoChange
                        } else {
                            let hcv = hue
                                .hcv_favouring_chroma(*self.chroma, min_sum)
                                .hued()
                                .expect("min_sum is in valid range");
                            debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                            Outcome::Clamped(hcv)
                        }
                    }
                    SetScalarPolicy::Accommodate => {
                        match hue.hcv_favouring_sum(*self.chroma, min_sum) {
                            Hued(hcv) => {
                                debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                                Outcome::Accommodated(hcv)
                            }
                            Grey(hcv) => Outcome::Accommodated(hcv),
                        }
                    }
                },
            }
        } else {
            let hcv = HCV::new_grey(Value::from_prop((new_sum / 3u64).into_prop()));
            if hcv.sum == self.sum {
                Outcome::NoChange
            } else {
                Outcome::Ok(hcv)
            }
        }
    }

    /// Try to create an HCV with the same hue and value but with the chroma value increased by the
    /// specified amount.
    /// If this is not possible and `policy` is `Clamp` return the nearest
    /// achievable result favouring `Value` else if `policy` is `Accommodate` return the
    /// nearest achievable result favouring `Chroma` else `Reject`. N.B. Clamping/accomodating
    /// may also involve slight `Hue` drift in addition to the `Chroma/Value` compromises.
    fn try_incr_chroma_prop(
        self,
        delta: Prop,
        policy: SetScalarPolicy,
        new_hue: Hue,
    ) -> Outcome<Self> {
        if self.chroma == Chroma::ONE {
            return Outcome::NoChange;
        }
        let new_c_prop = if delta <= Prop::ONE - self.chroma.into_prop() {
            (self.chroma.into_prop() + delta).into_prop()
        } else {
            Prop::ONE
        };
        if let Some(hue) = self.hue {
            let max_c_prop = hue
                .max_chroma_prop_for_sum(self.sum)
                .expect("sum is hue valid");
            if new_c_prop <= max_c_prop {
                let (sum, chroma) = hue
                    .adjust_favouring_sum(self.sum, new_c_prop)
                    .hued()
                    .expect("chroma is not zero");
                if chroma == self.chroma {
                    Outcome::NoChange
                } else {
                    let hcv = HCV {
                        hue: Some(hue),
                        chroma,
                        sum,
                    };
                    debug_assert!(hcv.is_valid(), "{hue:?} {chroma:?} {sum:?}");
                    Outcome::Ok(hcv)
                }
            } else {
                match policy {
                    SetScalarPolicy::Clamp => {
                        if max_c_prop == *self.chroma {
                            Outcome::NoChange
                        } else {
                            let hcv = hue
                                .hcv_favouring_chroma(max_c_prop, self.sum)
                                .hued()
                                .expect("chroma is not zero");
                            debug_assert!(hcv.is_valid(), "{hcv:?}");
                            Outcome::Clamped(hcv)
                        }
                    }
                    SetScalarPolicy::Accommodate => {
                        let (min_sum, max_sum) = hue
                            .sum_range_for_chroma_prop(new_c_prop)
                            .expect("chroma {new_c_prop:? is non zero}");
                        let new_sum = self.sum.max(min_sum).min(max_sum);
                        let hcv = hue
                            .hcv_favouring_sum(new_c_prop, new_sum)
                            .hued()
                            .expect("valid chroma is being increased");
                        debug_assert!(hcv.is_valid(), "{hcv:?}");
                        Outcome::Accommodated(hcv)
                    }
                    _ => Outcome::Rejected,
                }
            }
        } else {
            match policy {
                SetScalarPolicy::Accommodate => {
                    let (chroma, sum) = new_hue
                        .adjust_favouring_chroma_prop(new_c_prop, self.sum)
                        .hued()
                        .expect("chroma {new_c_prop:?} is non zero");
                    if chroma == self.chroma {
                        Outcome::NoChange
                    } else {
                        let hcv = HCV {
                            hue: Some(new_hue),
                            chroma,
                            sum,
                        };
                        debug_assert!(hcv.is_valid(), "{new_hue:?} {chroma:?} {sum:?}");
                        Outcome::Accommodated(hcv)
                    }
                }
                SetScalarPolicy::Clamp => {
                    let sum = self.sum.adjusted_to_hue_valid_sum();
                    let c_prop = new_hue
                        .max_chroma_prop_for_sum(sum)
                        .expect("{sum:?} is a valid hue sum")
                        .min(new_c_prop);
                    let chroma = new_hue.chroma_for_prop_and_sum(c_prop, sum);
                    if chroma == self.chroma {
                        Outcome::NoChange
                    } else {
                        let hcv = HCV {
                            hue: Some(new_hue),
                            chroma,
                            sum,
                        };
                        debug_assert!(hcv.is_valid(), "{hcv:?} sum = {sum:?}");
                        Outcome::Clamped(hcv)
                    }
                }
                SetScalarPolicy::Reject => Outcome::Rejected,
            }
        }
    }

    fn try_decr_chroma_prop(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self> {
        use HueResult::*;
        let new_c_prop: Prop = if delta <= *self.chroma {
            *self.chroma - delta
        } else {
            Prop::ZERO
        };
        if new_c_prop == *self.chroma || self.chroma == Chroma::ZERO {
            return Outcome::NoChange;
        }
        if let Some(hue) = self.hue {
            if new_c_prop == Prop::ZERO {
                match policy {
                    SetScalarPolicy::Reject => Outcome::Rejected,
                    SetScalarPolicy::Clamp => {
                        match hue.hcv_favouring_sum(Prop::ALMOST_ZERO, self.sum) {
                            Hued(hcv) => {
                                if hcv.chroma == self.chroma {
                                    Outcome::NoChange
                                } else {
                                    debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                                    Outcome::Clamped(hcv)
                                }
                            }
                            Grey(hcv) => Outcome::Accommodated(hcv),
                        }
                    }
                    SetScalarPolicy::Accommodate => {
                        let hcv = HCV::new_grey(self.value());
                        debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                        Outcome::Accommodated(hcv)
                    }
                }
            } else {
                match policy {
                    SetScalarPolicy::Reject => Outcome::Rejected,
                    SetScalarPolicy::Clamp => match hue.hcv_favouring_sum(new_c_prop, self.sum) {
                        Hued(hcv) => {
                            debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                            Outcome::Clamped(hcv)
                        }
                        Grey(hcv) => Outcome::Clamped(hcv),
                    },
                    SetScalarPolicy::Accommodate => {
                        match hue.hcv_favouring_chroma(new_c_prop, self.sum) {
                            Hued(hcv) => {
                                debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                                Outcome::Accommodated(hcv)
                            }
                            Grey(_) => Outcome::Rejected,
                        }
                    }
                }
            }
        } else {
            Outcome::Rejected
        }
    }

    fn try_rotated(self, angle: Angle, policy: SetHuePolicy) -> Option<Self> {
        println!("Rotate");
        match self.hue_angle() {
            None => None,
            Some(cur_angle) => {
                use HueResult::*;
                let new_angle = cur_angle + angle;
                if new_angle == cur_angle {
                    None
                } else {
                    let hue = Hue::from(new_angle);
                    match policy {
                        SetHuePolicy::FavourChroma => {
                            match hue.hcv_favouring_chroma(*self.chroma, self.sum) {
                                Hued(hcv) => {
                                    println!("rotated");
                                    debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                                    Some(hcv)
                                }
                                Grey(_) => None,
                            }
                        }
                        SetHuePolicy::FavourValue => {
                            match hue.hcv_favouring_sum(*self.chroma, self.sum) {
                                Hued(hcv) => {
                                    println!("rotated");
                                    debug_assert!(hcv.is_valid(), "bad hcv: {hcv:?}");
                                    Some(hcv)
                                }
                                Grey(_) => None,
                            }
                        }
                    }
                }
            }
        }
    }
}

impl<L: LightLevel> ManipulatedColour for RGB<L> {
    fn lightened(self, prop: Prop) -> Self {
        let compl = Prop::ONE - prop;
        let mut array = self.into_proportions();
        for item in &mut array {
            *item = (*item * compl + prop).into_prop();
        }
        RGB::<L>::from_proportions(array)
    }

    fn darkened(self, prop: Prop) -> Self {
        let compl = Prop::ONE - prop;
        let mut array = self.into_proportions();
        for item in &mut array {
            *item *= compl;
        }
        RGB::<L>::from_proportions(array)
    }

    fn saturated(self, prop: Prop) -> Self {
        HCV::from(self).saturated(prop).into_rgb()
    }

    fn greyed(self, prop: Prop) -> Self {
        HCV::from(self).greyed(prop).into_rgb()
    }

    fn rotated(self, angle: Angle) -> Self {
        HCV::from(self).rotated(angle).into_rgb()
    }

    fn try_incr_value(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self> {
        use Outcome::*;
        match self.into_hcv().try_incr_value(delta, policy) {
            Ok(hcv) => Ok(hcv.into_rgb::<L>()),
            Clamped(hcv) => Clamped(hcv.into_rgb::<L>()),
            Accommodated(hcv) => Accommodated(hcv.into_rgb::<L>()),
            NoChange => NoChange,
            Rejected => Rejected,
        }
    }

    fn try_decr_value(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self> {
        use Outcome::*;
        match self.into_hcv().try_decr_value(delta, policy) {
            Ok(hcv) => Ok(hcv.into_rgb::<L>()),
            Clamped(hcv) => Clamped(hcv.into_rgb::<L>()),
            Accommodated(hcv) => Accommodated(hcv.into_rgb::<L>()),
            NoChange => NoChange,
            Rejected => Rejected,
        }
    }

    fn try_incr_chroma_prop(
        self,
        delta: Prop,
        policy: SetScalarPolicy,
        new_hue: Hue,
    ) -> Outcome<Self> {
        use Outcome::*;
        match self.into_hcv().try_incr_chroma_prop(delta, policy, new_hue) {
            Ok(hcv) => Ok(hcv.into_rgb::<L>()),
            Clamped(hcv) => Clamped(hcv.into_rgb::<L>()),
            Accommodated(hcv) => Accommodated(hcv.into_rgb::<L>()),
            NoChange => NoChange,
            Rejected => Rejected,
        }
    }

    fn try_decr_chroma_prop(self, delta: Prop, policy: SetScalarPolicy) -> Outcome<Self> {
        use Outcome::*;
        match self.into_hcv().try_decr_chroma_prop(delta, policy) {
            Ok(hcv) => Ok(hcv.into_rgb::<L>()),
            Clamped(hcv) => Clamped(hcv.into_rgb::<L>()),
            Accommodated(hcv) => Accommodated(hcv.into_rgb::<L>()),
            NoChange => NoChange,
            Rejected => Rejected,
        }
    }

    fn try_rotated(self, angle: Angle, policy: SetHuePolicy) -> Option<Self> {
        match self.into_hcv().try_rotated(angle, policy) {
            None => None,
            Some(hcv) => Some(hcv.into_rgb::<L>()),
        }
    }
}

#[cfg(test)]
mod manipulate_tests;
