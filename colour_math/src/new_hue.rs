// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::{
    cmp::Ordering,
    fmt::{self, Debug, Formatter},
    ops::{Add, Deref, Div, Sub},
};

use serde::{Deserialize, Serialize};

use crate::{Angle, Chroma, Family, HCV, HueConstants, IntoRGB, LightLevel, RGB, Warmth};
use crate::{
    FromProps, OrdTripletErr, OrderedTriplet,
    fixed_denominator_rational_numbers::{self::*, debug::*},
};

#[derive(Debug, PartialEq, Eq)]
pub enum HueError<T: Sized + Clone + Copy + PartialEq + Eq + Debug> {
    IsGrey(T),
}

#[derive(Debug, PartialEq, Eq)]
pub enum HueResult<T: Sized + Clone + Copy + PartialEq + Eq + Debug> {
    Hued(T),
    Grey(T),
}

impl<T: Sized + Clone + Copy + PartialEq + Eq + Debug> HueResult<T> {
    pub fn hued(&self) -> Result<T, &'static str> {
        match self {
            Self::Hued(t) => Ok(*t),
            Self::Grey(_) => Err("attempt to get hued value from grey"),
        }
    }

    pub fn grey(&self) -> Result<T, &'static str> {
        match self {
            Self::Grey(t) => Ok(*t),
            Self::Hued(_) => Err("attempt to get grey value from hued"),
        }
    }
}

impl<T: Sized + Clone + Copy + PartialEq + Eq + Debug + ApproxEq> ApproxEq for HueResult<T> {
    fn approx_eq(&self, other: &Self, limit: Option<u64>) -> bool {
        match self {
            Self::Hued(t) => match other {
                Self::Hued(o) => t.approx_eq(o, limit),
                _ => false,
            },
            Self::Grey(t) => match other {
                Self::Grey(o) => t.approx_eq(o, limit),
                _ => false,
            },
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
// NB. These are in ascending order in agreement with Hue angle. So don't mess with them.
pub enum Sextant {
    BlueGreen,
    BlueRed,
    RedBlue,
    #[default]
    RedGreen,
    GreenRed,
    GreenBlue,
}

impl<L: LightLevel> TryFrom<RGB<L>> for Sextant {
    type Error = &'static str;

    fn try_from(rgb: RGB<L>) -> Result<Self, Self::Error> {
        use Sextant::*;
        match rgb.red().partial_cmp(&rgb.green()).unwrap() {
            Ordering::Equal => match rgb.red().partial_cmp(&rgb.blue()).unwrap() {
                Ordering::Equal => Err("grey"),    // R == G == B
                Ordering::Less => Ok(BlueRed),     // B > R == G - Blue
                Ordering::Greater => Ok(RedGreen), // R == G > B - Yellow
            },
            Ordering::Less => match rgb.red().partial_cmp(&rgb.blue()).unwrap() {
                Ordering::Equal => Ok(GreenBlue), // G > R == B - Green
                Ordering::Less => {
                    // G > R && B > R
                    match rgb.green().partial_cmp(&rgb.blue()).unwrap() {
                        Ordering::Equal => Ok(GreenBlue),   // G == B > R - Cyan
                        Ordering::Less => Ok(BlueGreen),    // B > G > R - BG
                        Ordering::Greater => Ok(GreenBlue), // G > B > R - GB
                    }
                }
                Ordering::Greater => Ok(GreenRed), // G > R > B - GR
            },
            Ordering::Greater => match rgb.red().partial_cmp(&rgb.blue()).unwrap() {
                Ordering::Equal => Ok(RedBlue), // R == B > G - Magenta
                Ordering::Less => Ok(BlueRed),  // B > R > G - BR
                Ordering::Greater => {
                    // R > G && R > B
                    match rgb.green().partial_cmp(&rgb.blue()).unwrap() {
                        Ordering::Equal => Ok(RedBlue),    // R > G == B - Red
                        Ordering::Less => Ok(RedBlue),     // R > B > G - RB
                        Ordering::Greater => Ok(RedGreen), // R > G > B - RG
                    }
                }
            },
        }
    }
}

// Let the compiler police APIs
#[derive(Serialize, Deserialize, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Param(pub Prop);

impl Deref for Param {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.0
    }
}

impl Debug for Param {
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        write!(formatter, "Param({:?})", f64::from_prop(self.into_prop()))
    }
}

impl IntoProp for Param {
    fn into_prop(self) -> Prop {
        self.0
    }
}

impl FromProp for Param {
    fn from_prop(prop: Prop) -> Self {
        Self(prop)
    }
}

impl AsProportion for Param {
    const ZERO: Self = Self(Prop::ZERO);
    const ALMOST_ZERO: Self = Self(Prop::ALMOST_ZERO);
    const ONE: Self = Self(Prop::ONE);
    const ALMOST_ONE: Self = Self(Prop::ALMOST_ONE);
    const ONE_QUARTER: Self = Self(Prop::ONE_QUARTER);
    const HALF: Self = Self(Prop::HALF);
    const THREE_QUARTERS: Self = Self(Prop::THREE_QUARTERS);
}

#[derive(Debug, Default, Clone, Copy, Deserialize, Serialize)]
pub struct Hue {
    pub sextant: Sextant,
    pub param: Param,
}

impl HueConstants for Hue {
    const RED: Self = Self {
        sextant: Sextant::RedBlue,
        param: Param::ZERO,
    };
    const GREEN: Self = Self {
        sextant: Sextant::GreenRed,
        param: Param::ZERO,
    };
    const BLUE: Self = Self {
        sextant: Sextant::BlueGreen,
        param: Param::ZERO,
    };

    const CYAN: Self = Self {
        sextant: Sextant::GreenBlue,
        param: Param::ONE,
    };
    const MAGENTA: Self = Self {
        sextant: Sextant::BlueRed,
        param: Param::ONE,
    };
    const YELLOW: Self = Self {
        sextant: Sextant::RedGreen,
        param: Param::ONE,
    };

    const BLUE_CYAN: Self = Self {
        sextant: Sextant::BlueGreen,
        param: Param::HALF,
    };
    const BLUE_MAGENTA: Self = Self {
        sextant: Sextant::BlueRed,
        param: Param::HALF,
    };
    const RED_MAGENTA: Self = Self {
        sextant: Sextant::RedBlue,
        param: Param::HALF,
    };
    const RED_YELLOW: Self = Self {
        sextant: Sextant::RedGreen,
        param: Param::HALF,
    };
    const GREEN_YELLOW: Self = Self {
        sextant: Sextant::GreenRed,
        param: Param::HALF,
    };
    const GREEN_CYAN: Self = Self {
        sextant: Sextant::GreenBlue,
        param: Param::HALF,
    };
}

impl PartialEq for Hue {
    fn eq(&self, other: &Self) -> bool {
        // We cant' gaurantee pure Red, Green, Blue, Cyan, Magenta and Yellow hues don't have different sextants
        use Sextant::*;
        match self.param {
            Param::ZERO => {
                if other.param == Param::ZERO {
                    match self.sextant {
                        RedGreen | RedBlue => [RedGreen, RedBlue].contains(&other.sextant),
                        GreenRed | GreenBlue => [GreenRed, GreenBlue].contains(&other.sextant),
                        BlueGreen | BlueRed => [BlueGreen, BlueRed].contains(&other.sextant),
                    }
                } else {
                    false
                }
            }
            Param::ONE => {
                if other.param == Param::ONE {
                    match self.sextant {
                        RedGreen | GreenRed => [RedGreen, GreenRed].contains(&other.sextant),
                        BlueGreen | GreenBlue => [BlueGreen, GreenBlue].contains(&other.sextant),
                        RedBlue | BlueRed => [RedBlue, BlueRed].contains(&other.sextant),
                    }
                } else {
                    false
                }
            }
            param => self.sextant == other.sextant && param == other.param,
        }
    }
}

impl Eq for Hue {}

impl ApproxEq for Hue {
    fn approx_eq(&self, other: &Self, limit: Option<u64>) -> bool {
        self.angle().approx_eq(&other.angle(), limit)
    }
}

impl Ord for Hue {
    fn cmp(&self, other: &Hue) -> Ordering {
        use Sextant::*;
        if self == other {
            Ordering::Equal
        } else {
            match self.sextant.cmp(&other.sextant) {
                Ordering::Less => Ordering::Less,
                Ordering::Greater => Ordering::Greater,
                Ordering::Equal => match self.sextant {
                    GreenBlue | RedGreen | BlueRed => self.param.cmp(&other.param),
                    GreenRed | RedBlue | BlueGreen => other.param.cmp(&self.param),
                },
            }
        }
    }
}

impl PartialOrd for Hue {
    fn partial_cmp(&self, other: &Hue) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<L: LightLevel> TryFrom<RGB<L>> for Hue {
    type Error = &'static str;

    /// Try to convert a `Hue` from an `RGB`. Fails if RGB is a grey.
    ///
    /// Examples:
    ///
    /// ```
    /// use colour_math::{new_hue::*, angle::*, HueConstants, RGB};
    /// use colour_math::fixed_denominator_rational_numbers::*;
    ///
    /// assert_eq!(Hue::try_from(RGB::<Prop>::RED), Ok(Hue::RED));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::GREEN), Ok(Hue::GREEN));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::BLUE), Ok(Hue::BLUE));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::CYAN), Ok(Hue::CYAN));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::MAGENTA), Ok(Hue::MAGENTA));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::YELLOW), Ok(Hue::YELLOW));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::RED_YELLOW), Ok(Hue::RED_YELLOW));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::GREEN_YELLOW), Ok(Hue::GREEN_YELLOW));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::RED_MAGENTA), Ok(Hue::RED_MAGENTA));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::BLUE_MAGENTA), Ok(Hue::BLUE_MAGENTA));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::GREEN_CYAN), Ok(Hue::GREEN_CYAN));
    /// assert_eq!(Hue::try_from(RGB::<Prop>::BLUE_CYAN), Ok(Hue::BLUE_CYAN));
    ///```
    fn try_from(rgb: RGB<L>) -> Result<Hue, Self::Error> {
        let sextant = Sextant::try_from(rgb)?;
        let param = OrderedTriplet::from(rgb)
            .sextant_param()
            .expect("sextant exists");
        Ok(Self { sextant, param })
    }
}

impl TryFrom<[Prop; 3]> for Hue {
    type Error = &'static str;

    fn try_from(props: [Prop; 3]) -> Result<Hue, Self::Error> {
        let rgb = RGB::<Prop>::from_proportions(props);
        Hue::try_from(rgb)
    }
}

impl Hue {
    /// Convert a `Hue` into an `Angle` from Red on the circular spectrum `+`ve towards Green and`-`ve towards Blue.
    ///
    /// Examples:
    ///
    /// ```
    /// use colour_math::{new_hue::*, angle::*, HueConstants, debug::*};
    /// use approximately_equal::*;
    ///
    /// assert_eq!(Hue::RED.angle(), Angle::RED);
    /// assert_eq!(Hue::GREEN.angle(), Angle::GREEN);
    /// assert_eq!(Hue::BLUE.angle(), Angle::BLUE);
    /// assert_approx_eq!(Hue::CYAN.angle(), Angle::CYAN, 1000);
    /// assert_approx_eq!(Hue::MAGENTA.angle(), Angle::MAGENTA, 1000);
    /// assert_approx_eq!(Hue::YELLOW.angle(), Angle::YELLOW, 1000);
    /// ```
    pub fn angle(&self) -> Angle {
        let k: FDRNum = self.param.into_prop().prop_into();
        let dividend = FDRNum::SQRT_3 * k / 2;
        let divisor = (FDRNum::ONE - k + k * k).sqrt();
        let angle = Angle::asin(dividend / divisor);
        match self.sextant {
            Sextant::BlueGreen => Angle::BLUE - angle,
            Sextant::BlueRed => Angle::BLUE + angle,
            Sextant::RedBlue => -angle,
            Sextant::RedGreen => angle,
            Sextant::GreenRed => Angle::GREEN - angle,
            Sextant::GreenBlue => Angle::GREEN + angle,
        }
    }

    pub fn warmth(&self) -> Warmth {
        use Sextant::*;
        let delta_warmth = Warmth::ONE_THIRD * self.param.into_prop();
        match self.sextant {
            GreenBlue | BlueGreen => Warmth::BLUE - delta_warmth,
            GreenRed | BlueRed => Warmth::BLUE + delta_warmth,
            RedGreen | RedBlue => Warmth::RED - delta_warmth,
        }
    }

    pub fn family(&self) -> Family {
        use Sextant::*;
        match self.sextant {
            GreenBlue => {
                if self.param < Param::HALF {
                    Family::Greens
                } else {
                    Family::Cyans
                }
            }
            BlueGreen => {
                if self.param < Param::HALF {
                    Family::Blues
                } else {
                    Family::Cyans
                }
            }
            GreenRed => {
                if self.param < Param::HALF {
                    Family::Greens
                } else {
                    Family::Yellows
                }
            }
            BlueRed => {
                if self.param < Param::HALF {
                    Family::Blues
                } else {
                    Family::Magentas
                }
            }
            RedGreen => {
                if self.param < Param::HALF {
                    Family::Reds
                } else {
                    Family::Yellows
                }
            }
            RedBlue => {
                if self.param < Param::HALF {
                    Family::Reds
                } else {
                    Family::Magentas
                }
            }
        }
    }

    pub fn max_chroma_rgb<T: LightLevel>(&self) -> RGB<T> {
        self.max_chroma_hcv().into_rgb::<T>()
    }

    pub fn max_chroma_hcv(&self) -> HCV {
        HCV {
            hue: Some(*self),
            chroma: Chroma::ONE,
            sum: self.sum_for_max_chroma(),
        }
    }

    pub fn sum_for_max_chroma(&self) -> UFDRNum {
        UFDRNum::ONE + *self.param
    }

    pub fn min_sum_for_chroma_prop(&self, c_prop: Prop) -> Option<UFDRNum> {
        match c_prop {
            Prop::ZERO => None,
            c_prop => Some(c_prop + *self.param * c_prop),
        }
    }

    pub fn max_sum_for_chroma_prop(&self, c_prop: Prop) -> Option<UFDRNum> {
        match c_prop {
            Prop::ZERO => None,
            c_prop => Some(UFDRNum::THREE - c_prop * 2u8 + *self.param * c_prop),
        }
    }

    pub fn sum_range_for_chroma_prop(&self, c_prop: Prop) -> Option<(UFDRNum, UFDRNum)> {
        let min = self.min_sum_for_chroma_prop(c_prop)?;
        let max = self.max_sum_for_chroma_prop(c_prop)?;
        Some((min, max))
    }

    pub fn min_sum_for_chroma(&self, chroma: Chroma) -> Option<UFDRNum> {
        debug_assert!(chroma.is_superficially_valid(), "Chroma: {chroma:?}");
        match chroma {
            Chroma::ZERO => None,
            Chroma::Neither(_) => Some(UFDRNum::ONE + *self.param),
            Chroma::Shade(c_prop) => self.min_sum_for_chroma_prop(c_prop),
            Chroma::Tint(_) => match self.param {
                Param::ZERO => Some(UFDRNum::ONE + UFDRNum(2)),
                Param::ONE => Some(UFDRNum::TWO + UFDRNum(1)),
                Param(p_prop) => Some(UFDRNum::ONE + p_prop + UFDRNum(3)),
            },
        }
    }

    pub fn max_sum_for_chroma(&self, chroma: Chroma) -> Option<UFDRNum> {
        debug_assert!(chroma.is_superficially_valid(), "Chroma: {chroma:?}");
        match chroma {
            Chroma::ZERO => None,
            Chroma::Neither(_) => Some(UFDRNum::ONE + *self.param),
            Chroma::Shade(_) => match self.param {
                Param::ZERO => Some(UFDRNum::ONE - UFDRNum(1)),
                Param::ONE => Some(UFDRNum::TWO - UFDRNum(2)),
                Param(p_prop) => Some(UFDRNum::ONE + p_prop - UFDRNum(3)),
            },
            Chroma::Tint(c_prop) => self.max_sum_for_chroma_prop(c_prop),
        }
    }

    pub fn sum_range_for_chroma(&self, chroma: Chroma) -> Option<(UFDRNum, UFDRNum)> {
        debug_assert!(chroma.is_superficially_valid());
        let min = self.min_sum_for_chroma(chroma)?;
        let max = self.max_sum_for_chroma(chroma)?;
        debug_assert!(min <= max);
        Some((min, max))
    }

    pub fn max_chroma_prop_for_sum(&self, sum: UFDRNum) -> Option<Prop> {
        debug_assert!(sum.is_valid_sum(), "sum: {sum:?}");
        let sum_for_max_chroma = UFDRNum::ONE + *self.param;
        let mut c_prop = match sum.cmp(&sum_for_max_chroma) {
            Ordering::Less => (sum / sum_for_max_chroma).into_prop(),
            Ordering::Equal => Prop::ONE,
            Ordering::Greater => {
                let dividend = UFDRNum::THREE - sum;
                let divisor = UFDRNum::TWO - *self.param;
                dividend.div(divisor).into_prop()
            }
        };
        if c_prop == Prop::ZERO {
            None
        } else {
            // N.B. Handle rounding error to ensure this is compatible with sum
            while sum < self.min_sum_for_chroma_prop(c_prop).unwrap() {
                c_prop -= Prop(1)
            }
            Some(c_prop)
        }
    }

    pub fn max_chroma_for_sum(&self, sum: UFDRNum) -> Option<Chroma> {
        debug_assert!(sum.is_valid_sum(), "sum: {sum:?}");
        if sum.is_hue_valid() {
            let c_prop = self.max_chroma_prop_for_sum(sum)?;
            let result = match sum.cmp(&(UFDRNum::ONE + c_prop)) {
                Ordering::Equal => Chroma::Neither(c_prop),
                Ordering::Less => Chroma::Shade(c_prop),
                Ordering::Greater => Chroma::Tint(c_prop),
            };
            Some(result)
        } else {
            None
        }
    }
}

impl Hue {
    /// Trim `sum` to the largest rounded value compatible with `c_prop` for this `Hue`.
    ///
    /// Examples:
    ///
    /// ```
    /// use approximately_equal::assert_approx_eq;
    /// use colour_math::{Chroma, new_hue::*};
    /// use colour_math::fixed_denominator_rational_numbers::{self::*, debug::*};
    /// use Sextant::*;
    ///
    /// assert_eq!(
    ///     Hue{sextant: RedGreen, param: Param::ZERO}.adjusted_sum(UFDRNum::TWO, Chroma::ONE),
    ///     HueResult::Hued(UFDRNum::ONE)
    /// ) ;
    /// assert_approx_eq!(
    ///     Hue{sextant: RedGreen, param: Param::HALF}.adjusted_sum(UFDRNum::TWO, Chroma::ONE),
    ///     HueResult::Hued(UFDRNum::from_rational_num(3, 2))
    /// ) ;
    /// ```
    pub fn adjusted_sum(self, sum: UFDRNum, chroma: Chroma) -> HueResult<UFDRNum> {
        debug_assert!(sum.is_valid_sum());
        match chroma {
            Chroma::ZERO => match sum % 3u8 {
                UFDRNum(1) => HueResult::Grey(sum - UFDRNum::ALMOST_ZERO),
                UFDRNum(2) => HueResult::Grey(sum + UFDRNum::ALMOST_ZERO),
                _ => HueResult::Grey(sum),
            },
            Chroma::ONE => HueResult::Hued(UFDRNum::ONE + *self.param),
            _ => {
                use OrdTripletErr::*;
                match OrderedTriplet::try_from((self.param, chroma, sum)) {
                    Ok(ordered_triplet) => HueResult::Hued(ordered_triplet.sum()),
                    Err(err) => match err {
                        ZeroChroma(ordered_triplet) => HueResult::Grey(ordered_triplet.sum()),
                        SumTooSmall(sum) => HueResult::Hued(sum),
                        SumTooLarge(sum) => HueResult::Hued(sum),
                        _ => HueResult::Grey(sum),
                    },
                }
            } // Chroma::Tint(c_prop) => match self.param {
              // Param::ZERO => {
              // let third = if sum <= UFDRNum::ONE {
              // UFDRNum::ALMOST_ZERO
              // } else {
              // sum.sub(UFDRNum::ONE)
              // .div(2u8)
              // .max(UFDRNum::ALMOST_ZERO)
              // .min(UFDRNum::ALMOST_ONE)
              // };
              // HueResult::Hued(UFDRNum::ONE + third * 2u8)
              // }
              // Param::ONE => {
              // let third = if sum <= UFDRNum::TWO {
              // UFDRNum::ALMOST_ZERO
              // } else {
              // sum.sub(UFDRNum::TWO)
              // .max(UFDRNum::ALMOST_ZERO)
              // .min(UFDRNum::ALMOST_ONE)
              // };
              // HueResult::Hued(UFDRNum::TWO + third)
              // }
              // Param(p_prop) => {
              // let max_chroma_sum = UFDRNum::ONE + p_prop;
              // if sum <= max_chroma_sum {
              // HueResult::Hued(max_chroma_sum + UFDRNum(3))
              // } else {
              // let third = sum
              // .sub(max_chroma_sum * c_prop)
              // .div(3u8)
              // .max(UFDRNum::ALMOST_ZERO)
              // .min(UFDRNum::ALMOST_ONE - UFDRNum::ALMOST_ZERO);
              // let first = (third + c_prop).min(UFDRNum::ONE);
              // let second = (sum - first - third).min(UFDRNum::ALMOST_ONE);
              // debug_assert!(first > second && second > third);
              // let sum = first + second + third;
              // debug_assert!(sum > max_chroma_sum);
              // HueResult::Hued(sum)
              // }
              // }
              // },
              // Chroma::Shade(c_prop) => match self.param {
              // Param::ZERO => {
              // HueResult::Hued(sum.max(UFDRNum::ALMOST_ZERO).min(UFDRNum::ALMOST_ONE))
              // }
              // Param::ONE => HueResult::Hued(sum.max(UFDRNum(2)).min(UFDRNum::ALMOST_ONE * 2u8)),
              // Param(p_prop) => {
              // let max_chroma_sum = UFDRNum::ONE + p_prop;
              // if sum >= max_chroma_sum {
              // HueResult::Hued(max_chroma_sum - UFDRNum(3))
              // } else {
              // let third = sum
              // .sub(max_chroma_sum * c_prop)
              // .div(3u8)
              // .min(UFDRNum::ONE - UFDRNum(3));
              // let first = (third + c_prop).min(UFDRNum::ONE);
              // let second = (sum - first - third).min(UFDRNum::ONE - UFDRNum(2));
              // debug_assert!(first > second && second > third);
              // let sum = first + second + third;
              // debug_assert!(sum < max_chroma_sum);
              // HueResult::Hued(sum)
              // }
              // }
              // },
              // Chroma::Neither(_) => HueResult::Hued(UFDRNum::ONE + *self.param),
        }
    }

    pub fn chroma_for_prop_and_sum(&self, c_prop: Prop, sum: UFDRNum) -> Chroma {
        match self.sum_for_max_chroma().cmp(&sum) {
            Ordering::Equal => Chroma::Neither(c_prop),
            Ordering::Greater => Chroma::Shade(c_prop),
            Ordering::Less => Chroma::Tint(c_prop),
        }
    }

    pub fn adjust_favouring_chroma_prop(
        &self,
        chroma: Chroma,
        sum: UFDRNum,
    ) -> HueResult<(Chroma, UFDRNum)> {
        use HueResult::*;
        debug_assert!(sum.is_valid_sum());
        match self.adjusted_sum(sum, chroma) {
            Hued(adj_sum) => {
                let chroma = self.chroma_for_prop_and_sum(*chroma, adj_sum);
                Hued((chroma, adj_sum))
            }
            Grey(adj_sum) => Grey((Chroma::ZERO, adj_sum)),
        }
    }

    pub fn adjust_favouring_sum(
        &self,
        sum: UFDRNum,
        chroma: Chroma,
    ) -> HueResult<(UFDRNum, Chroma)> {
        use HueResult::*;
        debug_assert!(sum.is_valid_sum());
        if chroma == Chroma::ZERO {
            Grey((sum.as_valid_grey_sum(), Chroma::ZERO))
        } else if let Some(max_chroma) = self.max_chroma_for_sum(sum) {
            let chroma = chroma.min(max_chroma);
            let sum = self
                .adjusted_sum(sum, chroma)
                .hued()
                .expect("chroma is non zero");
            let chroma = self.chroma_for_prop_and_sum(*chroma, sum);
            Hued((sum, chroma))
        } else {
            Grey((sum, Chroma::ZERO))
        }
    }
}

impl Hue {
    pub fn rgb_ordered_triplet(&self, sum: UFDRNum, chroma: Chroma) -> Option<[Prop; 3]> {
        match OrderedTriplet::try_from((self.param, chroma, sum)) {
            Ok(ordered_triplet) => Some(ordered_triplet.to_rgb_ordered_triplet(self.sextant)),
            Err(_) => None,
        }
    }
}

impl Hue {
    pub fn sum_in_chroma_prop_range(&self, sum: UFDRNum, c_prop: Prop) -> bool {
        if let Some((min_sum, max_sum)) = self.sum_range_for_chroma_prop(c_prop) {
            sum >= min_sum && sum <= max_sum
        } else {
            false
        }
    }

    pub fn sum_and_chroma_prop_are_compatible(&self, sum: UFDRNum, c_prop: Prop) -> bool {
        debug_assert!(sum.is_valid_sum());
        if c_prop == Prop::ZERO {
            sum % 3u8 == UFDRNum::ZERO
        } else if let Some((min_sum, max_sum)) = self.sum_range_for_chroma_prop(c_prop) {
            sum >= min_sum
                && sum <= max_sum
                && (sum - self.sum_for_max_chroma() * c_prop) % 3u8 == UFDRNum::ZERO
        } else {
            false
        }
    }
}

impl From<Angle> for Hue {
    fn from(angle: Angle) -> Self {
        match angle {
            Angle::RED => Hue::RED,
            Angle::GREEN => Hue::GREEN,
            Angle::BLUE => Hue::BLUE,
            Angle::CYAN => Hue::CYAN,
            Angle::MAGENTA => Hue::MAGENTA,
            Angle::YELLOW => Hue::YELLOW,
            Angle::BLUE_CYAN => Hue::BLUE_CYAN,
            Angle::BLUE_MAGENTA => Hue::BLUE_MAGENTA,
            Angle::RED_MAGENTA => Hue::RED_MAGENTA,
            Angle::RED_YELLOW => Hue::RED_YELLOW,
            Angle::GREEN_YELLOW => Hue::GREEN_YELLOW,
            Angle::GREEN_CYAN => Hue::GREEN_CYAN,
            _ => {
                fn f(angle: Angle) -> Param {
                    (angle.sin() / (Angle::GREEN - angle).sin())
                        .into_prop()
                        .prop_into()
                }
                if angle >= Angle::RED {
                    if angle < Angle::YELLOW {
                        Hue {
                            sextant: Sextant::RedGreen,
                            param: f(angle),
                        }
                        // Hue::Sextant(SextantHue(Sextant::RedYellow, f(angle)))
                    } else if angle < Angle::GREEN {
                        Hue {
                            sextant: Sextant::GreenRed,
                            param: f(Angle::GREEN - angle),
                        } // Hue::Sextant(SextantHue(Sextant::GreenYellow, f(Angle::GREEN - angle)))
                    } else {
                        Hue {
                            sextant: Sextant::GreenBlue,
                            param: f(angle - Angle::GREEN),
                        } // Hue::Sextant(SextantHue(Sextant::GreenCyan, f(angle - Angle::GREEN)))
                    }
                } else if angle > Angle::MAGENTA {
                    Hue {
                        sextant: Sextant::RedBlue,
                        param: f(-angle),
                    } // Hue::Sextant(SextantHue(Sextant::RedMagenta, f(-angle)))
                } else if angle > Angle::BLUE {
                    Hue {
                        sextant: Sextant::BlueRed,
                        param: f(Angle::GREEN + angle),
                    } // Hue::Sextant(SextantHue(Sextant::BlueMagenta, f(Angle::GREEN + angle)))
                } else {
                    Hue {
                        sextant: Sextant::BlueGreen,
                        param: f(-angle - Angle::GREEN),
                    } // Hue::Sextant(SextantHue(Sextant::BlueCyan, f(-angle - Angle::GREEN)))
                }
            }
        }
    }
}

impl Sub for Hue {
    type Output = Angle;

    fn sub(self, other: Self) -> Angle {
        self.angle().sub(other.angle())
    }
}

impl Add<Angle> for Hue {
    type Output = Self;

    fn add(self, angle: Angle) -> Self {
        Hue::from(self.angle().add(angle))
    }
}

impl Sub<Angle> for Hue {
    type Output = Self;

    fn sub(self, angle: Angle) -> Self {
        Hue::from(self.angle().sub(angle))
    }
}

#[cfg(test)]
mod tests;
