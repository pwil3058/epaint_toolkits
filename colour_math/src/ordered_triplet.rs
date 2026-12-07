// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;

// use approximately_equal::debug_assert_approx_eq;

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

impl TryFrom<(UFDRNum, Chroma, Param)> for OrderedTriplet {
    type Error = &'static str;

    /// Try to construct an `OrderedTriplet` from a sum, chroma proportion and a sextant parameter.
    ///
    /// Examples:
    ///
    /// //```
    /// use colour_math::{self::*, debug::ApproxEq, ordered_triplet::OrderedTriplet, fixed_denominator_rational_numbers::*};
    /// use approximately_equal::assert_approx_eq;
    ///
    /// assert_eq!(
    ///     OrderedTriplet::try_from((UFDRNum::ONE, Chroma::ONE, Param::ZERO)).unwrap(),
    ///     [Prop::ONE, Prop::ZERO, Prop::ZERO]
    /// );
    /// assert_eq!(
    ///     OrderedTriplet::try_from((UFDRNum::TWO, Chroma::ONE, Param::ONE)).unwrap(),
    ///     [Prop::ONE, Prop::ONE, Prop::ZERO]
    /// );
    /// assert!(
    ///     OrderedTriplet::try_from(
    ///         (UFDRNum::TWO, Chroma::Shade(Prop::HALF), Param::ONE)
    ///     ).is_ok()
    /// );
    /// //```
    fn try_from(
        (sum, chroma, hue_parameter): (UFDRNum, Chroma, Param),
    ) -> Result<OrderedTriplet, Self::Error> {
        if chroma == Chroma::ZERO {
            if sum % 3u8 == UFDRNum::ZERO {
                let value = (sum / 3u8).into_prop();
                Ok(Self([value, value, value]))
            } else {
                Err("Sum for zero chroma is not a multiple of 3.")
            }
        } else {
            let max_chroma_sum = UFDRNum::ONE + *hue_parameter;
            let min_sum = max_chroma_sum * *chroma;
            match sum.cmp(&min_sum) {
                Ordering::Less => Err("Sum is too small for chroma and sector parameter."),
                Ordering::Equal => Ok(Self([*chroma, *hue_parameter * *chroma, Prop::ZERO])),
                Ordering::Greater => {
                    let third = (sum - min_sum) / 3u8;
                    let first = third + *chroma;
                    if first.is_proportion() {
                        let second = sum - first - third;
                        debug_assert_eq!(first + second + third, sum);
                        debug_assert_eq!(first - third, UFDRNum::from_prop(*chroma));
                        debug_assert!(
                            first + second + third > max_chroma_sum,
                            "{:?} > {max_chroma_sum:?}",
                            (first + second + third)
                        );
                        Ok(Self([
                            first.into_prop(),
                            second.into_prop(),
                            third.into_prop(),
                        ]))
                    } else {
                        Err("Sum is too large for chroma and sector parameters")
                    }
                }
            }
        }
    }
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrdTripletErr {
    #[error("Hues cannot have zero Chroma: {0:?}")]
    ZeroChroma(OrderedTriplet),
    #[error("Hue sums must be 0 < sum < 1.")]
    BlackOrWhiteHue,
    #[error("Sum to small for chroma, try: {0:?}")]
    SumTooSmall(UFDRNum),
    #[error("Sum to large for chroma, try: {0:?}")]
    SumTooLarge(UFDRNum),
    #[error("Hue and chroma drifted")]
    SumAndHueDrifted,
}

impl TryFrom<(Param, Chroma, UFDRNum)> for OrderedTriplet {
    type Error = OrdTripletErr;

    fn try_from(
        (param, chroma, sum): (Param, Chroma, UFDRNum),
    ) -> Result<OrderedTriplet, OrdTripletErr> {
        use OrdTripletErr::*;

        if chroma == Chroma::ZERO {
            let channel = sum.div_3_rounded().into_prop();
            Err(ZeroChroma(Self([channel, channel, channel])))
        } else {
            let third_delta = *chroma * *param + *chroma;
            if sum < third_delta {
                Err(SumTooSmall(third_delta))
            } else {
                let third = (sum - third_delta).div_3_rounded();
                let first = third + *chroma;
                if first > UFDRNum::ONE {
                    Err(SumTooLarge(UFDRNum::ONE * 4u8 - first))
                } else {
                    let second = sum - first - third;
                    // let second = (sum - *chroma + *chroma * *param * 2u8).div_3_rounded();
                    let result = Self([first.into_prop(), second.into_prop(), third.into_prop()]);
                    // assert_approx_eq!(result.sextant_param(), Some(param));
                    // debug_assert_eq!(result.chroma(), Some(chroma));
                    Ok(result)
                }
            }
        }
    }
}
