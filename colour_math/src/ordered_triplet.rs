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

impl TryFrom<(Param, Chroma, UFDRNum)> for OrderedTriplet {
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
    ///     OrderedTriplet::try_from((Param::ZERO, Chroma::ONE, UFDRNum::ONE)).unwrap(),
    ///     [Prop::ONE, Prop::ZERO, Prop::ZERO]
    /// );
    /// assert_eq!(
    ///     OrderedTriplet::try_from((Param::ONE, Chroma::ONE, UFDRNum::TWO)).unwrap(),
    ///     [Prop::ONE, Prop::ONE, Prop::ZERO]
    /// );
    /// assert!(
    ///     OrderedTriplet::try_from((Param::ONE, Chroma::Shade(Prop::HALF), UFDRNum::TWO)).is_ok()
    /// );
    /// //```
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
                    //let second = sum - first - third;
                    let second = third + *chroma * *param;
                    let result = Self([first.into_prop(), second.into_prop(), third.into_prop()]);
                    // debug_assert_eq!(result.sum(), sum);
                    // debug_assert_eq!(result.chroma(), Some(chroma));
                    Ok(result)
                }
            }
        }
    }
}
