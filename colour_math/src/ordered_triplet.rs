// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;

use crate::fixed_denominator_rational_numbers::self::*;
use crate::{Chroma, IntoProp, IntoProps, LightLevel, Param, Prop, RGB, Sextant, UFDRNum};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct OrderedTriplet([Prop; 3]);

impl OrderedTriplet {
    pub fn first(&self) -> Prop {
        self.0[0]
    }

    pub fn second(&self) -> Prop {
        self.0[1]
    }

    pub fn third(&self) -> Prop {
        self.0[2]
    }
}

impl PartialEq<[Prop; 3]> for OrderedTriplet {
    fn eq(&self, other: &[Prop; 3]) -> bool {
        self.0 == *other
    }
}

impl PartialEq<OrderedTriplet> for [Prop; 3] {
    fn eq(&self, other: &OrderedTriplet) -> bool {
        other == self
    }
}

impl<L: LightLevel> From<RGB<L>> for OrderedTriplet {
    fn from(rgb: RGB<L>) -> Self {
        let mut ot = rgb.into_proportions();
        ot.sort_by(|l, r| r.cmp(l));
        Self(ot)
    }
}

impl From<[Prop; 3]> for OrderedTriplet {
    fn from(props: [Prop; 3]) -> Self {
        let mut ot = props;
        ot.sort_by(|l, r| r.cmp(l));
        Self(ot)
    }
}

impl From<OrderedTriplet> for [Prop; 3] {
    fn from(ot: OrderedTriplet) -> Self {
        ot.0
    }
}

impl OrderedTriplet {
    pub const BLACK: Self = Self([Prop::ZERO, Prop::ZERO, Prop::ZERO]);
    pub const WHITE: Self = Self([Prop::ONE, Prop::ONE, Prop::ONE]);
    /// Is this a valid OrderedTriplet?
    ///
    /// Example:
    ///
    /// ```
    /// use colour_math::{Prop, ordered_triplet::OrderedTriplet, RGB, HueConstants};
    ///
    /// assert!(OrderedTriplet::from(RGB::<u8>::YELLOW).is_valid())
    /// ```
    pub fn is_valid(&self) -> bool {
        self.0.is_sorted_by(|l, r| l >= r)
    }

    /// Is this a zero chroma triplet.
    ///
    /// ```
    /// use colour_math::{self::*, ordered_triplet::OrderedTriplet};
    ///
    /// assert!(OrderedTriplet::from(RGB::<u8>::WHITE).is_grey());
    /// assert!(!OrderedTriplet::from(RGB::<u8>::CYAN).is_grey());
    /// ```
    #[inline]
    pub fn is_grey(&self) -> bool {
        self.first() == self.third()
    }

    /// The sum of our elements.
    pub fn sum(self) -> UFDRNum {
        self.0.into_iter().fold(UFDRNum::ZERO, |sum, i| sum + i)
    }

    /// If we're not grey return the sector constant for our values?
    ///
    /// Examples:
    ///
    /// ```
    /// use colour_math::{
    ///     self::*, debug::ApproxEq, ordered_triplet::OrderedTriplet,
    ///      fixed_denominator_rational_numbers::*
    /// };
    /// use approximately_equal::assert_approx_eq;
    ///
    /// assert_eq!(OrderedTriplet::from(RGB::<u8>::RED).sextant_param(), Some(Param::ZERO));
    /// assert_approx_eq!(
    ///     OrderedTriplet::from(RGB::<Prop>::rgb_from([0.7, 0.35, 0.35])).
    ///     sextant_param().unwrap(), Param::ZERO
    /// );
    /// assert_eq!(OrderedTriplet::from(RGB::<u8>::YELLOW).sextant_param(), Some(Param::ONE));
    /// assert_eq!(
    ///     OrderedTriplet::from(RGB::<Prop>::rgb_from([1.0, 1.0, 0.2])).sextant_param(),
    ///     Some(Param::ONE)
    /// );
    /// assert_eq!(
    ///     OrderedTriplet::from(RGB::<Prop>::rgb_from([0.5, 0.5, 0.4])).sextant_param(),
    ///     Some(Param::ONE)
    /// );
    /// assert_eq!(OrderedTriplet::from(RGB::<Prop>::RED_YELLOW).sextant_param(), Some(Param::HALF));
    /// assert_approx_eq!(
    ///     OrderedTriplet::from(RGB::<Prop>::rgb_from([0.7, 0.35, 0.0])).sextant_param().unwrap(),
    ///     Param::HALF
    /// );
    /// assert_approx_eq!(
    ///     OrderedTriplet::from(RGB::<Prop>::rgb_from([0.7, 0.35, 0.2])).sextant_param().unwrap(),
    ///     Param(Prop::from_fraction(3, 10)), 1000
    /// );
    /// assert_approx_eq!(
    ///     OrderedTriplet::from(RGB::<Prop>::rgb_from([0.6, 0.2, 0.0])).sextant_param().unwrap(),
    ///     Param(Prop::from_fraction(1, 3)), 1000
    /// );
    /// ```
    pub fn sextant_param(self) -> Option<Param> {
        debug_assert!(self.is_valid(), "{self:?}");
        if self.is_grey() {
            None
        } else if self.second() == self.third() {
            // Red, Blue or Green hue
            Some(Param::ZERO)
        } else if self.first() == self.second() {
            // Cyan, Magent or Yellow hue
            Some(Param::ONE)
        } else {
            // one of the myriad of other colours
            let divisor = self.first() - self.third();
            let dividend = self.second() - self.third();
            let value = dividend / divisor;
            debug_assert_eq!(
                (self.sum() - (UFDRNum::ONE + value) * divisor) / 3u8,
                UFDRNum::from_prop(self.third()),
                "{self:?}, {value:?}"
            );
            Some(value.into_prop().prop_into())
        }
    }

    #[inline]
    pub fn chroma_prop(self) -> Prop {
        self.first() - self.third()
    }

    /// Return the our chroma proportion.
    ///
    /// Examples:
    ///
    /// ```
    /// use colour_math::{self::*, debug::ApproxEq, ordered_triplet::OrderedTriplet, fixed_denominator_rational_numbers::*};
    /// use approximately_equal::assert_approx_eq;
    ///
    /// assert_eq!(OrderedTriplet::from(RGB::<Prop>::WHITE).chroma(), None);
    /// assert_eq!(OrderedTriplet::from(RGB::<Prop>::RED).chroma().unwrap(), Chroma::Neither(Prop::ONE));
    /// assert_eq!(OrderedTriplet::from(RGB::<Prop>::CYAN).chroma().unwrap(), Chroma::Neither(Prop::ONE));
    /// assert_eq!(OrderedTriplet::from(RGB::<Prop>::BLUE_CYAN).chroma().unwrap(), Chroma::Neither(Prop::ONE));
    /// assert_approx_eq!(OrderedTriplet::from(RGB::<Prop>::RED/2).chroma().unwrap(), Chroma::Shade(Prop::HALF));
    /// assert_approx_eq!(OrderedTriplet::from(RGB::<Prop>::CYAN/2).chroma().unwrap(), Chroma::Shade(Prop::HALF));
    /// assert!(OrderedTriplet::from(RGB::<Prop>::rgb_from([0.8, 0.6, 0.4])).chroma().is_some());
    ///```
    pub fn chroma(self) -> Option<Chroma> {
        if self.is_grey() {
            None
        } else {
            let c_prop = self.chroma_prop();
            match self
                .sum()
                .cmp(&(UFDRNum::ONE + ((self.second() - self.third()) / c_prop)))
            {
                Ordering::Less => Some(Chroma::Shade(c_prop)),
                Ordering::Equal => Some(Chroma::Neither(c_prop)),
                Ordering::Greater => Some(Chroma::Tint(c_prop)),
            }
        }
    }

    /// Convert to an `RGB` ordered triplet.
    ///
    /// Examples:
    ///
    /// ```
    /// use colour_math::{
    ///     self::*, debug::ApproxEq, ordered_triplet::OrderedTriplet,
    ///     fixed_denominator_rational_numbers::*
    /// };
    /// use Sextant::*;
    ///
    /// let ordered_triplet = OrderedTriplet::from([Prop::THREE_QUARTERS, Prop::HALF, Prop::ONE_QUARTER]);
    ///
    /// assert_eq!(
    ///     ordered_triplet.to_rgb_ordered_triplet(BlueGreen),
    ///     [Prop::ONE_QUARTER, Prop::HALF, Prop::THREE_QUARTERS]
    /// );
    /// assert_eq!(
    ///     ordered_triplet.to_rgb_ordered_triplet(BlueRed),
    ///     [Prop::HALF, Prop::ONE_QUARTER, Prop::THREE_QUARTERS]
    /// );
    /// assert_eq!(
    ///     ordered_triplet.to_rgb_ordered_triplet(RedBlue),
    ///     [ Prop::THREE_QUARTERS, Prop::ONE_QUARTER, Prop::HALF]
    /// );
    /// assert_eq!(
    ///     ordered_triplet.to_rgb_ordered_triplet(RedGreen),
    ///     [ Prop::THREE_QUARTERS, Prop::HALF, Prop::ONE_QUARTER]
    /// );
    /// assert_eq!(
    ///     ordered_triplet.to_rgb_ordered_triplet(GreenRed),
    ///     [ Prop::HALF, Prop::THREE_QUARTERS, Prop::ONE_QUARTER]
    /// );
    /// assert_eq!(
    ///     ordered_triplet.to_rgb_ordered_triplet(GreenBlue),
    ///     [ Prop::ONE_QUARTER,Prop::THREE_QUARTERS, Prop::HALF]
    /// );
    /// ```
    pub fn to_rgb_ordered_triplet(self, sextant: Sextant) -> [Prop; 3] {
        match sextant {
            Sextant::BlueGreen => [self.third(), self.second(), self.first()],
            Sextant::BlueRed => [self.second(), self.third(), self.first()],
            Sextant::RedBlue => [self.first(), self.third(), self.second()],
            Sextant::RedGreen => [self.first(), self.second(), self.third()],
            Sextant::GreenRed => [self.second(), self.first(), self.third()],
            Sextant::GreenBlue => [self.third(), self.first(), self.second()],
        }
    }
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrdTripletErr {
    #[error("Hues cannot have zero Chroma: {0:?}")]
    ZeroChroma(OrderedTriplet),
    #[error("Sum to small for chroma, try: {0:?}")]
    SumTooSmall(UFDRNum),
    #[error("Sum to large for chroma, try: {0:?}")]
    SumTooLarge(UFDRNum),
}

impl TryFrom<(Param, Prop, UFDRNum)> for OrderedTriplet {
    type Error = OrdTripletErr;

    /// Try to construct an `OrderedTriplet` from a sum, chroma and a sextant parameter.
    /// The vast majority of the combinations of these three properties do not represent
    /// a real colour and will be rejected. In addition, the inability to accurately represent
    /// real numbers on a computer mean that the resulting triplet will not have a hue parameter
    /// exactly the same as the requested value - this problem is worse for smaller sum values.
    /// One consequence of this, for chroma near the maximum, is that although the numerical value
    /// of the triplet's will be accurate it's `Shade`/`Tint`/`Neither` may not be the same as
    /// requested.
    ///
    /// Examples:
    ///
    /// //```
    /// use colour_math::{
    ///     self::*, debug::ApproxEq, ordered_triplet::OrderedTriplet,
    ///     fixed_denominator_rational_numbers::*
    /// };
    /// use approximately_equal::assert_approx_eq;
    ///
    /// assert_eq!(
    ///     OrderedTriplet::try_from((Param::ZERO, Prop::ONE, UFDRNum::ONE)).unwrap(),
    ///     [Prop::ONE, Prop::ZERO, Prop::ZERO]
    /// );
    /// assert_eq!(
    ///     OrderedTriplet::try_from((Param::ONE, Prop::ONE, UFDRNum::TWO)).unwrap(),
    ///     [Prop::ONE, Prop::ONE, Prop::ZERO]
    /// );
    /// assert!(
    ///     OrderedTriplet::try_from((Param::ONE, Prop::HALF, UFDRNum::TWO)).is_ok()
    /// );
    /// //```
    fn try_from(
        (param, c_prop, sum): (Param, Prop, UFDRNum),
    ) -> Result<OrderedTriplet, OrdTripletErr> {
        use OrdTripletErr::*;

        if c_prop == Prop::ZERO {
            let channel = sum.div_3_rounded().into_prop();
            Err(ZeroChroma(Self([channel, channel, channel])))
        } else {
            let third_delta = c_prop * *param + c_prop;
            if sum < third_delta {
                Err(SumTooSmall(third_delta))
            } else {
                let third = (sum - third_delta).div_3_rounded();
                let first = third + c_prop;
                if first > UFDRNum::ONE {
                    Err(SumTooLarge(UFDRNum::ONE * 4u8 - first))
                } else {
                    //let second = sum - first - third;
                    let second = third + c_prop * *param;
                    let result = Self([first.into_prop(), second.into_prop(), third.into_prop()]);
                    // debug_assert_eq!(result.sum(), sum);
                    // debug_assert_eq!(result.chroma(), Some(chroma));
                    Ok(result)
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome<T> {
    Ok(T),
    Clamped(T),
    Accommodated(T),
    NoChange,
}

impl<T> Outcome<T> {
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

    pub fn unwrap_or(self, default: T) -> T {
        match self {
            Outcome::Ok(t) | Outcome::Clamped(t) | Outcome::Accommodated(t) => t,
            Outcome::NoChange => default,
        }
    }
}

impl OrderedTriplet {
    /// Reconstructs an `OrderedTriplet` for a valid `target_sum` in `[min_sum, max_sum]`,
    /// preserving `c_prop` and `hue_param` with `first >= second >= third`.
    pub fn from_valid_sum_chroma_param(target_sum: UFDRNum, c_prop: Prop, hue_param: Prop) -> Self {
        let min_sum = c_prop * hue_param + c_prop;
        debug_assert!(target_sum >= min_sum);

        let third = ((target_sum - min_sum) / 3u8).into_prop();
        let first = (third + c_prop).into_prop();
        let second = (third + c_prop * hue_param).into_prop();
        Self([first, second, third])
    }

    pub fn decr_value(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        use Ordering::*;
        use Outcome::*;

        if delta == Prop::ZERO || self.first() == Prop::ZERO {
            return NoChange;
        }

        match self.chroma_prop() {
            Prop::ZERO => match delta.cmp(&self.first()) {
                Equal => Ok(Self::BLACK),
                Less => {
                    let v = self.first() - delta;
                    Ok(Self([v, v, v]))
                }
                Greater => {
                    if clamp {
                        Clamped(Self::BLACK)
                    } else {
                        Accommodated(Self::BLACK)
                    }
                }
            },
            c_prop => {
                let sum = self.sum();
                let sum_delta = delta * 3u8;
                let hue_param = ((self.second() - self.third()) / c_prop).into_prop();
                let min_sum = c_prop * hue_param + c_prop;

                if clamp {
                    if sum <= min_sum {
                        NoChange
                    } else if sum_delta >= sum || sum - sum_delta < min_sum {
                        let second = (c_prop * hue_param).into_prop();
                        Clamped(Self([c_prop, second, Prop::ZERO]))
                    } else {
                        Ok(Self::from_valid_sum_chroma_param(
                            sum - sum_delta,
                            c_prop,
                            hue_param,
                        ))
                    }
                } else {
                    match sum_delta.cmp(&sum) {
                        Equal => Ok(Self::BLACK),
                        Greater => Accommodated(Self::BLACK),
                        Less => {
                            let target_sum = sum - sum_delta;
                            if target_sum < min_sum {
                                let new_c = (target_sum / (Prop::ONE + hue_param)).into_prop();
                                let second = (new_c * hue_param).into_prop();
                                Accommodated(Self([new_c, second, Prop::ZERO]))
                            } else {
                                Ok(Self::from_valid_sum_chroma_param(
                                    target_sum, c_prop, hue_param,
                                ))
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn incr_value(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        use Ordering::*;
        use Outcome::*;

        if delta == Prop::ZERO || self.third() == Prop::ONE {
            return NoChange;
        }

        match self.chroma_prop() {
            Prop::ZERO => {
                let room = Prop::ONE - self.first();
                match delta.cmp(&room) {
                    Equal => Ok(Self::WHITE),
                    Less => {
                        let v = (self.first() + delta).into_prop();
                        Ok(Self([v, v, v]))
                    }
                    Greater => {
                        if clamp {
                            Clamped(Self::WHITE)
                        } else {
                            Accommodated(Self::WHITE)
                        }
                    }
                }
            }
            c_prop => {
                let sum = self.sum();
                let sum_delta = delta * 3u8;
                let hue_param = ((self.second() - self.third()) / c_prop).into_prop();
                // Max sum when first == Prop::ONE (third = c_prop.complement()):
                // max_sum = 3 * (1 - c) + c * (1 + h) = 3 - 2*c + c*h
                let max_third = c_prop.complement();
                let max_sum = max_third * 3u8 + c_prop * hue_param + c_prop;
                let max_room = UFDRNum::THREE - sum;

                if clamp {
                    if sum >= max_sum {
                        NoChange
                    } else if sum_delta >= max_room || sum + sum_delta > max_sum {
                        let second = (max_third + c_prop * hue_param).into_prop();
                        Clamped(Self([Prop::ONE, second, max_third]))
                    } else {
                        Ok(Self::from_valid_sum_chroma_param(
                            sum + sum_delta,
                            c_prop,
                            hue_param,
                        ))
                    }
                } else {
                    match sum_delta.cmp(&max_room) {
                        Equal => Ok(Self::WHITE),
                        Greater => Accommodated(Self::WHITE),
                        Less => {
                            let target_sum = sum + sum_delta;
                            if target_sum > max_sum {
                                // Reduce chroma so first == Prop::ONE at target_sum:
                                // 3 - target_sum = c_new * (2 - hue_param)
                                let denom = UFDRNum::TWO - hue_param;
                                let new_c = ((UFDRNum::THREE - target_sum) / denom).into_prop();
                                let third = new_c.complement();
                                let second = (third + new_c * hue_param).into_prop();
                                Accommodated(Self([Prop::ONE, second, third]))
                            } else {
                                Ok(Self::from_valid_sum_chroma_param(
                                    target_sum, c_prop, hue_param,
                                ))
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn decr_chroma(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        use Ordering::*;
        use Outcome::*;

        let c_prop = self.chroma_prop();
        if delta == Prop::ZERO || c_prop == Prop::ZERO {
            return NoChange;
        }

        let sum = self.sum();
        let grey_val = (sum / 3u8).into_prop();
        let grey = Self([grey_val, grey_val, grey_val]);

        match delta.cmp(&c_prop) {
            Equal => Ok(grey),
            Greater => {
                if clamp {
                    Clamped(grey)
                } else {
                    Accommodated(grey)
                }
            }
            Less => {
                let hue_param = ((self.second() - self.third()) / c_prop).into_prop();
                let new_c = c_prop - delta;
                // Reducing chroma shrinks [min_sum, max_sum], so current `sum` is always valid
                Ok(Self::from_valid_sum_chroma_param(sum, new_c, hue_param))
            }
        }
    }

    pub fn incr_chroma(&self, delta: Prop, clamp: bool) -> Outcome<Self> {
        use Outcome::*;

        let c_prop = self.chroma_prop();
        if delta == Prop::ZERO || c_prop == Prop::ONE {
            return NoChange;
        }

        // For an achromatic grey (c_prop == ZERO), default hue_param to ZERO (pure primary)
        let hue_param = if c_prop == Prop::ZERO {
            Prop::ZERO
        } else {
            ((self.second() - self.third()) / c_prop).into_prop()
        };

        let sum = self.sum();
        if sum == UFDRNum::ZERO || sum == UFDRNum::THREE {
            // Pure black or pure white cannot gain chroma without changing value
            return if clamp {
                NoChange
            } else {
                // Accommodate by moving toward mid-value (sum = 1 + hue_param) at requested chroma
                let target_c = (c_prop + delta).min(UFDRNum::ONE).into_prop();
                let second = (target_c * hue_param).into_prop();
                Accommodated(Self([target_c, second, Prop::ZERO]))
            };
        }

        // Max chroma at fixed `sum` and `hue_param`:
        // 1) third >= 0  => c <= sum / (1 + hue_param)
        // 2) first <= 1  => c <= (3 - sum) / (2 - hue_param)
        let max_c_low = sum / (Prop::ONE + hue_param);
        let max_c_high = (UFDRNum::THREE - sum) / (UFDRNum::TWO - hue_param);
        let max_c = max_c_low.min(max_c_high).min(UFDRNum::ONE).into_prop();

        let desired_c = (c_prop + delta).min(UFDRNum::ONE).into_prop();

        if clamp {
            if c_prop >= max_c {
                NoChange
            } else if desired_c > max_c {
                Clamped(Self::from_valid_sum_chroma_param(sum, max_c, hue_param))
            } else {
                Ok(Self::from_valid_sum_chroma_param(sum, desired_c, hue_param))
            }
        } else if desired_c <= max_c {
            Ok(Self::from_valid_sum_chroma_param(sum, desired_c, hue_param))
        } else {
            // Accommodate by adjusting sum to the nearest valid sum for `desired_c`:
            // - If dark (sum < min_sum_for_desired_c): raise sum to min_sum (third = 0)
            // - If bright (sum > max_sum_for_desired_c): lower sum to max_sum (first = 1)
            let min_sum = desired_c * hue_param + desired_c;
            if sum < min_sum {
                let second = (desired_c * hue_param).into_prop();
                Accommodated(Self([desired_c, second, Prop::ZERO]))
            } else {
                let third = desired_c.complement();
                let second = (third + desired_c * hue_param).into_prop();
                Accommodated(Self([Prop::ONE, second, third]))
            }
        }
    }
}
