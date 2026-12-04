// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.
use std::convert::From;

use super::*;

use approximately_equal::*;

use crate::{
    ColourAttributes, FromProps, RGBConstants,
    attributes::Chroma,
    hcv::IntoHCV,
    new_hue::{Hue, Sextant::*},
    rgb::{IntoRGB, RGB},
};

const NON_ZERO_CHROMA_PROPS: [f64; 7] = [0.01, 0.025, 0.5, 0.75, 0.9, 0.99, 1.0];
const SHADE_TINT_CHROMA_PROPS: [f64; 8] = [0.001, 0.01, 0.025, 0.5, 0.75, 0.9, 0.99, 0.999];
const VALID_HUE_SUMS: [f64; 22] = [
    0.00001,
    0.01,
    0.025,
    0.5,
    0.75,
    0.9,
    0.99999,
    1.0,
    1.000000001,
    1.025,
    1.5,
    1.75,
    1.9,
    1.99999,
    2.0,
    2.000000001,
    2.025,
    2.5,
    2.75,
    2.9,
    2.99,
    2.9999,
];
const HUE_PARAMS: [f64; 14] = [
    0.0, 0.001, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.99, 0.999, 1.0,
];

impl Sextant {
    pub const SEXTANTS: [Self; 6] = [
        Sextant::BlueGreen,
        Sextant::BlueRed,
        Sextant::RedBlue,
        Sextant::RedGreen,
        Sextant::GreenRed,
        Sextant::GreenBlue,
    ];

    fn indices(&self) -> (usize, usize, usize) {
        match self {
            Sextant::BlueGreen => (2, 1, 0),
            Sextant::BlueRed => (2, 0, 1),
            Sextant::RedBlue => (0, 2, 1),
            Sextant::RedGreen => (0, 1, 2),
            Sextant::GreenRed => (1, 0, 2),
            Sextant::GreenBlue => (1, 2, 0),
        }
    }
}

impl Hue {
    const PRIMARIES_AND_SECONDARIES: [Self; 6] = [
        Hue::RED,
        Hue::GREEN,
        Hue::BLUE,
        Hue::CYAN,
        Hue::MAGENTA,
        Hue::YELLOW,
    ];

    fn indices(&self) -> (usize, usize, usize) {
        self.sextant.indices()
    }

    fn max_chroma_rgb_for_sum<L: LightLevel>(&self, sum: UFDRNum) -> Option<RGB<L>> {
        debug_assert!(sum.is_valid_sum(), "sum: {sum:?}");
        match sum {
            UFDRNum::ZERO | UFDRNum::THREE => None,
            sum => {
                let max_c_prop = self.max_chroma_prop_for_sum(sum)?;
                let triplet = self.rgb_ordered_triplet(sum, max_c_prop)?;
                Some(RGB::<L>::from_proportions(triplet))
            }
        }
    }

    fn hcv_for_sum_and_chroma(&self, sum: UFDRNum, chroma: Chroma) -> Option<HCV> {
        debug_assert!(sum.is_valid_sum());
        // println!("chroma IN: {chroma:?}");
        let (chroma, sum) = self
            .adjust_favouring_chroma_prop(chroma, sum)
            .hued()
            .unwrap();
        // println!("chroma OUT: {chroma:?}");
        Some(HCV {
            hue: Some(*self),
            chroma,
            sum,
        })
    }

    fn darkest_hcv_for_chroma(&self, chroma: Chroma) -> Option<HCV> {
        debug_assert!(chroma.is_superficially_valid());
        let sum = self.min_sum_for_chroma(chroma)?;
        self.hcv_for_sum_and_chroma(sum, chroma)
    }

    fn lightest_hcv_for_chroma(&self, chroma: Chroma) -> Option<HCV> {
        debug_assert!(chroma.is_superficially_valid());
        let sum = self.max_sum_for_chroma(chroma)?;
        self.hcv_for_sum_and_chroma(sum, chroma)
    }

    fn rgb_for_sum_and_chroma<T: LightLevel>(
        &self,
        sum: UFDRNum,
        chroma: Chroma,
    ) -> Option<RGB<T>> {
        debug_assert!(chroma.is_superficially_valid() && sum.is_valid_sum());
        // println!("chroma IN: {chroma:?}");
        let (chroma, sum) = self
            .adjust_favouring_chroma_prop(chroma, sum)
            .hued()
            .expect("chroma isn't zero");
        // println!("chroma OUT: {chroma:?}");
        Some(
            HCV {
                hue: Some(*self),
                chroma,
                sum,
            }
            .into_rgb(),
        )
    }

    fn darkest_rgb_for_chroma<T: LightLevel>(&self, chroma: Chroma) -> Option<RGB<T>> {
        debug_assert!(chroma.is_superficially_valid());
        let sum = self.min_sum_for_chroma(chroma)?;
        self.rgb_for_sum_and_chroma(sum, chroma)
    }

    fn lightest_rgb_for_chroma<T: LightLevel>(&self, chroma: Chroma) -> Option<RGB<T>> {
        debug_assert!(chroma.is_superficially_valid());
        let sum = self.max_sum_for_chroma(chroma)?;
        self.rgb_for_sum_and_chroma(sum, chroma)
    }
}

#[test]
fn ordered_triplet() {
    let rgb = RGB::<Prop>::YELLOW;
    let chroma = rgb.chroma();
    let hue = rgb.hue().unwrap();
    let sum = rgb.sum();
    let ot = OrderedTriplet::try_from((sum, chroma, hue.param)).unwrap();
    assert_eq!([Prop::ONE, Prop::ONE, Prop::ZERO], ot);
}

#[test]
fn hue_approx_eq() {
    assert!(Hue::RED.approx_eq(&Hue::RED, None));
    assert!(!Hue::RED.approx_eq(&Hue::BLUE, None));
    assert!(!Hue::RED.approx_eq(&Hue::BLUE, Some(Prop::ONE.prop_into())));

    assert!(Hue::CYAN.approx_eq(&Hue::CYAN, None));
    assert!(!Hue::CYAN.approx_eq(&Hue::MAGENTA, None));
    assert!(!Hue::CYAN.approx_eq(&Hue::MAGENTA, Some(Prop::ONE.prop_into())));

    for rgb_hue in Hue::PRIMARIES.iter() {
        for cmy_hue in Hue::SECONDARIES.iter() {
            assert!(!rgb_hue.approx_eq(cmy_hue, None));
            assert!(!rgb_hue.approx_eq(cmy_hue, Some(Prop::ONE.prop_into())));
            assert!(!cmy_hue.approx_eq(rgb_hue, None));
            assert!(!cmy_hue.approx_eq(rgb_hue, Some(Prop::ONE.prop_into())));
        }
    }

    assert_not_approx_eq!(
        Hue {
            sextant: RedGreen,
            param: Param(Prop(0x1000000000))
        },
        Hue {
            sextant: GreenRed,
            param: Param(Prop(0x1000000000))
        },
    );
}

#[test]
fn hue_from_rgb() {
    for rgb in RGB::<u64>::GREYS.iter() {
        assert!(Hue::try_from(*rgb).is_err());
    }
    let fractions = [
        [1_u64, 10],
        [2, 10],
        [3, 10],
        [4, 10],
        [5, 10],
        [6, 10],
        [7, 10],
        [8, 10],
        [9, 10],
    ];
    let rgb_iter = RGB::<u64>::PRIMARIES
        .iter()
        .chain(RGB::<u64>::SECONDARIES.iter());
    let hue_iter = Hue::PRIMARIES.iter().chain(Hue::SECONDARIES.iter());
    for (rgb, hue) in rgb_iter.zip(hue_iter) {
        assert_eq!(Hue::try_from(*rgb), Ok(*hue));
        for fraction in &fractions {
            assert_eq!(Hue::try_from(*rgb * Prop::from(*fraction)), Ok(*hue));
        }
    }
    for (rgb, hue) in RGB::<u64>::IN_BETWEENS.iter().zip(Hue::IN_BETWEENS.iter()) {
        assert_eq!(Hue::try_from(*rgb), Ok(*hue));
        for fraction in &fractions {
            assert_approx_eq!(
                Hue::try_from(*rgb * Prop::from(*fraction)).unwrap(),
                *hue,
                0x5
            );
        }
    }
}

#[test]
fn hue_max_chroma_rgb() {
    for (hue, rgb) in Hue::PRIMARIES.iter().zip(RGB::<f64>::PRIMARIES.iter()) {
        assert_eq!(hue.max_chroma_rgb(), *rgb);
    }
    for (hue, rgb) in Hue::SECONDARIES.iter().zip(RGB::<f64>::SECONDARIES.iter()) {
        assert_eq!(hue.max_chroma_rgb(), *rgb);
    }
    for (hue, rgb) in Hue::IN_BETWEENS.iter().zip(RGB::<f64>::IN_BETWEENS.iter()) {
        assert_eq!(hue.max_chroma_rgb(), *rgb);
    }
}

#[test]
fn hue_to_from_angle() {
    for (angle, hue) in Angle::PRIMARIES.iter().zip(Hue::PRIMARIES.iter()) {
        assert_eq!(Hue::from(*angle), *hue);
        assert_eq!(hue.angle(), *angle);
    }
    for (angle, hue) in Angle::SECONDARIES.iter().zip(Hue::SECONDARIES.iter()) {
        assert_eq!(Hue::from(*angle), *hue);
        assert_approx_eq!(hue.angle(), *angle, 1000);
    }
    for (angle, hue) in Angle::IN_BETWEENS.iter().zip(Hue::IN_BETWEENS.iter()) {
        assert_eq!(Hue::from(*angle), *hue);
        assert_approx_eq!(hue.angle(), *angle, 1000);
    }
    let param = Param(Prop::prop_from(0.2679491924311227_f64));
    use Sextant::*;
    for (angle, sextant) in [
        (Angle::from((15, 0, 0)), RedGreen),
        (Angle::from((105, 0, 0)), GreenRed),
        (Angle::from((135, 0, 0)), GreenBlue),
        (-Angle::from((15, 0, 0)), RedBlue),
        (-Angle::from((105, 0, 0)), BlueRed),
        (-Angle::from((135, 0, 0)), BlueGreen),
    ] {
        let hue = Hue { sextant, param };
        assert_approx_eq!(Hue::from(angle), hue, 0x10000);
        assert_approx_eq!(hue.angle(), angle, 0x1000);
    }
}

#[test]
fn hue_add_sub_angle() {
    for hue in Hue::PRIMARIES
        .iter()
        .chain(Hue::SECONDARIES.iter())
        .chain(Hue::IN_BETWEENS.iter())
    {
        for angle in &[
            Angle::from(15),
            Angle::from(-15),
            Angle::from(135),
            Angle::from(-135),
        ] {
            assert_approx_eq!((*hue + *angle).angle(), hue.angle() + *angle, 0x1000);
            assert_approx_eq!((*hue - *angle).angle(), hue.angle() - *angle, 0x1000);
        }
    }
}

#[test]
fn rgb_ordered_triplet() {
    let light_levels: [Prop; 17] = [
        Prop::ZERO,
        Prop(1),
        Prop(2),
        Prop(3),
        Prop::ONE / 100,
        Prop::ONE / 10,
        Prop::ONE / 5,
        Prop::ONE / 3,
        Prop::ONE / 2,
        Prop::ONE * Prop::from([7, 10]),
        Prop::ONE * Prop::from([8, 10]),
        Prop::ONE * Prop::from([9, 10]),
        Prop::ONE * Prop::from([99, 100]),
        Prop::ONE - Prop(3),
        Prop::ONE - Prop(2),
        Prop::ONE - Prop(1),
        Prop::ONE,
    ];
    //Valid primary and secondary hue colours
    for first in &light_levels[1..] {
        for others in &light_levels {
            if others < first {
                for props in [
                    [*first, *others, *others],
                    [*others, *first, *others],
                    [*others, *others, *first],
                    [*others, *first, *first],
                    [*first, *others, *first],
                    [*first, *first, *others],
                ] {
                    let rgb = RGB::<u64>::from_proportions(props);
                    let hue = Hue::try_from(rgb).expect("shouldn't be grey");
                    let array = hue
                        .rgb_ordered_triplet(rgb.sum(), rgb.chroma_prop())
                        .expect("should be ok");
                    assert_eq!(props, array)
                }
                let second = others;
                for third in &light_levels {
                    if third < second {
                        use Sextant::*;
                        for sextant in [RedGreen, RedBlue, GreenBlue, GreenRed, BlueRed, BlueGreen]
                        {
                            let rgb = match sextant {
                                RedBlue => RGB::<u64>::from_proportions([*first, *third, *second]),
                                RedGreen => RGB::<u64>::from_proportions([*first, *second, *third]),
                                GreenRed => RGB::<u64>::from_proportions([*second, *first, *third]),
                                GreenBlue => {
                                    RGB::<u64>::from_proportions([*third, *first, *second])
                                }
                                BlueGreen => {
                                    RGB::<u64>::from_proportions([*third, *second, *first])
                                }
                                BlueRed => RGB::<u64>::from_proportions([*second, *third, *first]),
                            };
                            let hue = match sextant {
                                RedBlue => {
                                    Hue::try_from([*first, *third, *second].into_rgb::<Prop>())
                                        .unwrap()
                                }
                                RedGreen => {
                                    Hue::try_from([*first, *second, *third].into_rgb::<Prop>())
                                        .unwrap()
                                }
                                GreenRed => {
                                    Hue::try_from([*second, *first, *third].into_rgb::<Prop>())
                                        .unwrap()
                                }
                                GreenBlue => {
                                    Hue::try_from([*third, *first, *second].into_rgb::<Prop>())
                                        .unwrap()
                                }
                                BlueGreen => {
                                    Hue::try_from([*third, *second, *first].into_rgb::<Prop>())
                                        .unwrap()
                                }
                                BlueRed => {
                                    Hue::try_from([*second, *third, *first].into_rgb::<Prop>())
                                        .unwrap()
                                }
                            };
                            let array = hue
                                .rgb_ordered_triplet(rgb.sum(), rgb.chroma_prop())
                                .expect("should be legal");
                            assert_eq!(RGB::<u64>::from_proportions(array), rgb);
                            let rgb = hue.max_chroma_rgb();
                            //make sure we hit Chroma::Neither at least once
                            let array = hue
                                .rgb_ordered_triplet(rgb.sum(), rgb.chroma_prop())
                                .expect("should be legal");
                            assert_eq!(RGB::<u64>::from_proportions(array), rgb);
                        }
                    }
                }
            }
        }
    }
    for red in light_levels.iter() {
        for green in light_levels.iter() {
            for blue in light_levels.iter() {
                let array = [*red, *green, *blue];
                if let Ok(hue) = Hue::try_from(array.into_rgb::<Prop>()) {
                    let rgb = RGB::<u64>::from_proportions(array);
                    let sum = rgb.sum();
                    let chroma = rgb.chroma();
                    let array_out = hue.rgb_ordered_triplet(sum, chroma.into_prop()).unwrap();
                    assert_eq!(array, array_out);
                } else {
                    assert!(RGB::<u64>::from_proportions(array).is_grey());
                }
            }
        }
    }
}

#[test]
fn darkest_rgb_for_chroma_prop() {
    for in_hue in Hue::PRIMARIES_AND_SECONDARIES {
        for c_prop in NON_ZERO_CHROMA_PROPS
            .iter()
            .map(|v| Prop::prop_from(*v))
            .rev()
        {
            let min_sum = in_hue.min_sum_for_chroma_prop(c_prop).unwrap();
            let array = in_hue.rgb_ordered_triplet(min_sum, c_prop).unwrap();
            let rgb = RGB::<u64>::from_proportions(array);
            assert_eq!(min_sum, rgb.sum());
            assert_eq!(c_prop, rgb.chroma_prop());
            let hue = Hue::try_from(rgb).unwrap();
            assert_eq!(hue, in_hue);
        }
    }
    for sextant in Sextant::SEXTANTS {
        for param in HUE_PARAMS.iter().map(|v| Prop::prop_from(*v).prop_into()) {
            let sextant_hue = Hue { sextant, param };
            for c_prop in NON_ZERO_CHROMA_PROPS
                .iter()
                .map(|v| Prop::prop_from(*v))
                .rev()
            {
                let min_sum = sextant_hue.min_sum_for_chroma_prop(c_prop).unwrap();
                if let Some(array) = sextant_hue.rgb_ordered_triplet(min_sum, c_prop) {
                    let rgb = RGB::<u64>::from_proportions(array);
                    assert_eq!(min_sum, rgb.sum());
                    assert_eq!(c_prop, rgb.chroma_prop());
                    let hue = Hue::try_from(rgb).unwrap();
                    assert_approx_eq!(hue, sextant_hue, 10000);
                }
            }
        }
    }
}

#[test]
fn lightest_rgb_for_chroma_prop() {
    for in_hue in Hue::PRIMARIES_AND_SECONDARIES {
        for c_prop in NON_ZERO_CHROMA_PROPS
            .iter()
            .map(|v| Prop::prop_from(*v))
            .rev()
        {
            let max_sum = in_hue.max_sum_for_chroma_prop(c_prop).unwrap();
            let array = in_hue.rgb_ordered_triplet(max_sum, c_prop).unwrap();
            let rgb = RGB::<u64>::from_proportions(array);
            assert_eq!(max_sum, rgb.sum());
            assert_eq!(c_prop, rgb.chroma_prop());
            let hue = Hue::try_from(rgb).unwrap();
            assert_eq!(hue, in_hue);
        }
    }
    for sextant in Sextant::SEXTANTS {
        for param in HUE_PARAMS.iter().map(|v| Prop::prop_from(*v).prop_into()) {
            let sextant_hue = Hue { sextant, param };
            for c_prop in NON_ZERO_CHROMA_PROPS
                .iter()
                .map(|v| Prop::prop_from(*v))
                .rev()
            {
                let max_sum = sextant_hue.max_sum_for_chroma_prop(c_prop).unwrap();
                let array = sextant_hue.rgb_ordered_triplet(max_sum, c_prop).unwrap();
                let rgb = RGB::<u64>::from_proportions(array);
                assert_eq!(max_sum, rgb.sum());
                assert_eq!(c_prop, rgb.chroma_prop());
                let hue = Hue::try_from(rgb).unwrap();
                assert_approx_eq!(hue, sextant_hue, 10000);
            }
        }
    }
}

// TODO: this test needs to be improved
#[test]
fn max_chroma_and_sum_ranges() {
    for hue in &Hue::PRIMARIES {
        assert!(hue.sum_range_for_chroma_prop(Prop::ZERO).is_none());
        assert_eq!(
            hue.sum_range_for_chroma_prop(Prop::ONE),
            Some((UFDRNum::ONE, UFDRNum::ONE))
        );
        for item in NON_ZERO_CHROMA_PROPS.iter() {
            let prop = Prop::prop_from(*item);
            match prop {
                Prop::ONE => {
                    let range = hue.sum_range_for_chroma_prop(prop).unwrap();
                    assert_eq!(range.0, range.1);
                    let max_chroma = hue.max_chroma_for_sum(range.0).unwrap();
                    assert_eq!(max_chroma, Chroma::ONE);
                }
                prop => {
                    let range = hue.sum_range_for_chroma_prop(prop).unwrap();
                    let max_chroma = hue.max_chroma_for_sum(range.0).unwrap();
                    assert_approx_eq!(max_chroma, Chroma::Shade(prop), 0xF);
                    let max_chroma = hue.max_chroma_for_sum(range.1).unwrap();
                    assert_approx_eq!(max_chroma, Chroma::Tint(prop), 0xF);
                }
            }
        }
    }
    for hue in &Hue::SECONDARIES {
        assert!(hue.sum_range_for_chroma_prop(Prop::ZERO).is_none());
        assert_eq!(
            hue.sum_range_for_chroma_prop(Prop::ONE),
            Some((UFDRNum::TWO, UFDRNum::TWO))
        );
        for item in NON_ZERO_CHROMA_PROPS.iter() {
            let prop = Prop::prop_from(*item);
            match prop {
                Prop::ONE => {
                    let range = hue.sum_range_for_chroma_prop(prop).unwrap();
                    assert_eq!(range.0, range.1);
                    let max_chroma = hue.max_chroma_for_sum(range.0).unwrap();
                    assert_eq!(max_chroma, Chroma::ONE);
                }
                prop => {
                    let range = hue.sum_range_for_chroma_prop(prop).unwrap();
                    let max_chroma = hue.max_chroma_for_sum(range.0).unwrap();
                    assert_approx_eq!(max_chroma, Chroma::Shade(prop), 0xF);
                    let max_chroma = hue.max_chroma_for_sum(range.1).unwrap();
                    assert_approx_eq!(max_chroma, Chroma::Tint(prop), 0xF);
                }
            }
        }
    }
    for sextant in Sextant::SEXTANTS {
        for param_f64 in HUE_PARAMS {
            let param: Param = Prop::prop_from(param_f64).prop_into();
            let hue = Hue { sextant, param };
            assert!(hue.sum_range_for_chroma_prop(Prop::ZERO).is_none());
            assert_eq!(
                hue.sum_range_for_chroma_prop(Prop::ONE),
                Some((UFDRNum::ONE + *param, UFDRNum::ONE + *param,))
            );
        }
    }
}

#[test]
fn primary_max_chroma_rgbs() {
    for (hue, expected_rgb) in Hue::PRIMARIES.iter().zip(RGB::<u64>::PRIMARIES.iter()) {
        assert_eq!(
            hue.max_chroma_rgb_for_sum(UFDRNum::ONE).unwrap(),
            *expected_rgb
        );
        assert!(hue.max_chroma_rgb_for_sum::<u64>(UFDRNum::ZERO).is_none());
        assert!(hue.max_chroma_rgb_for_sum::<u64>(UFDRNum::THREE).is_none());
        for sum in [
            UFDRNum::from(0.0001_f64),
            UFDRNum::from(0.25_f64),
            UFDRNum::from(0.5_f64),
            UFDRNum::from(0.75_f64),
            UFDRNum::from(0.9999_f64),
        ]
        .iter()
        {
            let mut array = [Prop::ZERO, Prop::ZERO, Prop::ZERO];
            array[hue.indices().0 as usize] = (*sum).into_prop();
            let expected: RGB<u64> = array.into_rgb();
            if let Some(rgb) = hue.max_chroma_rgb_for_sum::<u64>(*sum) {
                assert_eq!(rgb.sum(), *sum);
                assert_eq!(rgb, expected);
                assert_eq!(rgb.hue().unwrap(), *hue);
            }
        }
        for sum in [
            UFDRNum::from(1.0001_f64),
            UFDRNum::from(1.5_f64),
            UFDRNum::TWO,
            UFDRNum::from(2.0001_f64),
            UFDRNum::from(2.25_f64),
            UFDRNum::from(2.5_f64),
            UFDRNum::from(2.75_f64),
            UFDRNum::from(2.9999_f64),
        ]
        .iter()
        {
            let mut array = [Prop::ONE, Prop::ONE, Prop::ONE];
            array[hue.indices().1 as usize] = ((*sum - UFDRNum::ONE) / 2u8).into_prop();
            array[hue.indices().2 as usize] = ((*sum - UFDRNum::ONE) / 2u8).into_prop();
            let expected: RGB<u64> = array.into_rgb();
            if let Some(rgb) = hue.max_chroma_rgb_for_sum::<u64>(*sum) {
                assert_eq!(rgb.sum(), *sum);
                assert_approx_eq!(rgb, expected, 100);
                assert_approx_eq!(rgb.hue().unwrap(), *hue, 10000);
            }
        }
    }
}

#[test]
fn secondary_max_chroma_rgbs() {
    for (hue, expected_rgb) in Hue::SECONDARIES.iter().zip(RGB::<u64>::SECONDARIES.iter()) {
        assert_approx_eq!(
            hue.max_chroma_rgb_for_sum::<u64>(UFDRNum::TWO).unwrap(),
            *expected_rgb
        );
        assert!(hue.max_chroma_rgb_for_sum::<u64>(UFDRNum::ZERO).is_none());
        assert!(hue.max_chroma_rgb_for_sum::<u64>(UFDRNum::THREE).is_none());
        for sum in [
            UFDRNum::from(0.0001_f64),
            UFDRNum::from(0.25_f64),
            UFDRNum::from(0.5_f64),
            UFDRNum::from(0.75_f64),
            UFDRNum::ONE,
            UFDRNum::from(1.5_f64),
            UFDRNum::from(1.9999_f64),
        ] {
            let mut array = [Prop::ZERO, Prop::ZERO, Prop::ZERO];
            array[hue.indices().0 as usize] = (sum / 2u8).into_prop();
            array[hue.indices().1 as usize] = (sum / 2u8).into_prop();
            let expected: RGB<f64> = array.into_rgb();
            let rgb = hue.max_chroma_rgb_for_sum::<f64>(sum).unwrap();
            assert_approx_eq!(rgb.sum(), sum);
            assert_approx_eq!(rgb, expected, 0x100000);
            assert_approx_eq!(rgb.hue().unwrap(), *hue, 0x10000);
        }
        for sum in [
            UFDRNum::from(2.0001_f64),
            UFDRNum::from(2.25_f64),
            UFDRNum::from(2.5_f64),
            UFDRNum::from(2.75_f64),
            UFDRNum::from(2.9999_f64),
        ] {
            let mut array = [Prop::ONE, Prop::ONE, Prop::ONE];
            array[hue.indices().2 as usize] = (sum - UFDRNum::TWO).into_prop();
            let expected: RGB<u64> = array.into_rgb();
            let rgb = hue.max_chroma_rgb_for_sum::<u64>(sum).unwrap();
            assert_eq!(rgb.sum(), sum);
            assert_eq!(rgb, expected);
            assert_eq!(rgb.hue().unwrap(), *hue);
        }
    }
}

#[test]
fn other_max_chroma_rgbs() {
    for sextant in Sextant::SEXTANTS {
        for item in HUE_PARAMS.iter() {
            let param: Param = Prop::prop_from(*item).prop_into();
            let hue = Hue { sextant, param };
            assert!(hue.max_chroma_rgb_for_sum::<u64>(UFDRNum::ZERO).is_none());
            assert!(hue.max_chroma_rgb_for_sum::<u64>(UFDRNum::THREE).is_none());
            for item in VALID_HUE_SUMS.iter() {
                let sum = UFDRNum::from(*item);
                let rgb = hue
                    .max_chroma_rgb_for_sum::<Prop>(sum)
                    .expect("sum is valid for hues");
                assert_eq!(sum, rgb.sum());
                assert_approx_eq!(rgb.chroma_prop(), *hue.max_chroma_for_sum(sum).unwrap());
                assert_approx_eq!(rgb.hue().unwrap(), hue, 0x100000);
            }
        }
    }
}

#[test]
fn lightest_darkest_hcv_for_chroma() {
    let hues: Vec<Hue> = Hue::PRIMARIES
        .iter()
        .chain(Hue::SECONDARIES.iter())
        .chain(Hue::IN_BETWEENS.iter())
        .cloned()
        .collect();
    let hcvs: Vec<HCV> = HCV::PRIMARIES
        .iter()
        .chain(HCV::SECONDARIES.iter())
        .chain(HCV::IN_BETWEENS.iter())
        .cloned()
        .collect();
    for (hue, hcv) in hues.iter().zip(hcvs.iter()) {
        assert_eq!(hue.lightest_hcv_for_chroma(Chroma::ZERO), None);
        assert_eq!(hue.darkest_hcv_for_chroma(Chroma::ZERO), None);
        assert_eq!(hue.lightest_hcv_for_chroma(Chroma::ONE), Some(*hcv));
        assert_eq!(hue.darkest_hcv_for_chroma(Chroma::ONE), Some(*hcv));
        for prop in SHADE_TINT_CHROMA_PROPS.iter().map(|f| Prop::prop_from(*f)) {
            let shade_chroma = Chroma::Shade(prop);
            let darkest_shade = hue.darkest_hcv_for_chroma(shade_chroma).unwrap();
            assert_approx_eq!(darkest_shade.hue.unwrap(), *hue, 10000);
            assert_eq!(darkest_shade.chroma(), shade_chroma);
            let lightest_shade = hue.lightest_hcv_for_chroma(shade_chroma).unwrap();
            assert_approx_eq!(lightest_shade.hue.unwrap(), *hue, 10000);
            assert_approx_eq!(lightest_shade.chroma(), shade_chroma, 0xd0000);
            assert!(darkest_shade.sum < lightest_shade.sum);
            let tint_chroma = Chroma::Tint(prop);
            let darkest_tint = hue.darkest_hcv_for_chroma(tint_chroma).unwrap();
            assert_approx_eq!(darkest_tint.hue.unwrap(), *hue, 0xd00);
            assert_approx_eq!(*darkest_tint.chroma(), *tint_chroma, 1000);
            let lightest_tint = hue.lightest_hcv_for_chroma(tint_chroma).unwrap();
            assert_approx_eq!(lightest_tint.hue.unwrap(), *hue, 10000);
            assert_eq!(lightest_tint.chroma(), tint_chroma);
            assert!(darkest_tint.sum < lightest_tint.sum);
            assert!(lightest_shade.sum < darkest_tint.sum);
        }
    }
    for sextant in Sextant::SEXTANTS {
        for item in HUE_PARAMS {
            let param: Param = (item).into_prop().prop_into();
            let hue = Hue { sextant, param };
            assert_eq!(hue.darkest_hcv_for_chroma(Chroma::ZERO), None);
            assert_eq!(hue.lightest_hcv_for_chroma(Chroma::ZERO), None);
            for prop in SHADE_TINT_CHROMA_PROPS.iter().map(|a| Prop::prop_from(*a)) {
                let shade_chroma = Chroma::Shade(prop);
                let darkest_shade = hue.darkest_hcv_for_chroma(shade_chroma).unwrap();
                assert_approx_eq!(darkest_shade.hue.unwrap(), hue, 0xF0000);
                assert_eq!(darkest_shade.chroma(), shade_chroma);
                let lightest_shade = hue.lightest_hcv_for_chroma(shade_chroma).unwrap();
                assert_approx_eq!(lightest_shade.hue.unwrap(), hue, 0xF0000);
                assert_eq!(lightest_shade.chroma_prop(), shade_chroma.into_prop());
                assert!(darkest_shade.sum < lightest_shade.sum);
                let tint_chroma = Chroma::Tint(prop);
                let darkest_tint = hue.darkest_hcv_for_chroma(tint_chroma).unwrap();
                assert_approx_eq!(darkest_tint.hue.unwrap(), hue, 0xF0000);
                assert_eq!(darkest_tint.chroma_prop(), tint_chroma.into_prop());
                let lightest_tint = hue.lightest_hcv_for_chroma(tint_chroma).unwrap();
                assert_approx_eq!(lightest_tint.hue.unwrap(), hue, 0xF0000);
                assert_eq!(lightest_tint.chroma(), tint_chroma);
                assert!(darkest_tint.sum < lightest_tint.sum);
                assert!(lightest_shade.sum < darkest_tint.sum);
            }
        }
    }
}

#[test]
fn lightest_darkest_rgb_for_chroma() {
    let hues: Vec<Hue> = Hue::PRIMARIES
        .iter()
        .chain(Hue::SECONDARIES.iter())
        .chain(Hue::IN_BETWEENS.iter())
        .cloned()
        .collect();
    let hcvs: Vec<HCV> = HCV::PRIMARIES
        .iter()
        .chain(HCV::SECONDARIES.iter())
        .chain(HCV::IN_BETWEENS.iter())
        .cloned()
        .collect();
    for (hue, hcv) in hues.iter().zip(hcvs.iter()) {
        assert_eq!(hue.darkest_rgb_for_chroma::<u64>(Chroma::ZERO), None);
        assert_eq!(hue.lightest_rgb_for_chroma::<u64>(Chroma::ZERO), None);
        assert_eq!(
            hue.darkest_rgb_for_chroma::<u64>(Chroma::ONE),
            Some((*hcv).into_rgb::<u64>())
        );
        assert_eq!(
            hue.lightest_rgb_for_chroma::<u64>(Chroma::ONE),
            Some((*hcv).into_rgb::<u64>())
        );
        for prop in SHADE_TINT_CHROMA_PROPS.iter().map(|f| Prop::prop_from(*f)) {
            let shade_chroma = Chroma::Shade(prop);
            let darkest_shade = hue.darkest_rgb_for_chroma::<u64>(shade_chroma).unwrap();
            assert_approx_eq!(darkest_shade.hue().unwrap(), *hue, 0x400);
            assert_eq!(darkest_shade.chroma(), shade_chroma);
            let lightest_shade = hue.lightest_rgb_for_chroma::<u64>(shade_chroma).unwrap();
            assert_approx_eq!(lightest_shade.hue().unwrap(), *hue, 0x400);
            assert_eq!(lightest_shade.chroma(), shade_chroma);
            assert!(darkest_shade.sum() < lightest_shade.sum());
            let tint_chroma = Chroma::Tint(prop);
            let darkest_tint = hue.darkest_rgb_for_chroma::<u64>(tint_chroma).unwrap();
            assert_approx_eq!(darkest_tint.hue().unwrap(), *hue, 0x400);
            assert_eq!(darkest_tint.chroma(), tint_chroma);
            let lightest_tint = hue.lightest_rgb_for_chroma::<u64>(tint_chroma).unwrap();
            assert_approx_eq!(lightest_tint.hue().unwrap(), *hue, 10000);
            assert_eq!(lightest_tint.chroma(), tint_chroma);
            assert!(darkest_tint.sum() < lightest_tint.sum());
            assert!(lightest_shade.sum() < darkest_tint.sum());
        }
    }
    for sextant in Sextant::SEXTANTS {
        for item in HUE_PARAMS.iter() {
            let param = Param::from_prop(Prop::prop_from(*item));
            let hue = Hue { sextant, param };
            assert_eq!(hue.darkest_rgb_for_chroma::<u64>(Chroma::ZERO), None);
            assert_eq!(hue.lightest_rgb_for_chroma::<u64>(Chroma::ZERO), None);
            assert_eq!(
                hue.darkest_rgb_for_chroma::<u64>(Chroma::ONE),
                Some(hue.max_chroma_rgb::<u64>())
            );
            assert_eq!(
                hue.lightest_rgb_for_chroma::<u64>(Chroma::ONE),
                Some(hue.max_chroma_rgb::<u64>())
            );
            for prop in SHADE_TINT_CHROMA_PROPS.iter().map(|f| Prop::prop_from(*f)) {
                let shade_chroma = Chroma::Shade(prop);
                let darkest_shade = hue.darkest_rgb_for_chroma::<u64>(shade_chroma).unwrap();
                assert_approx_eq!(darkest_shade.hue().unwrap(), hue, 0xF0000);
                assert_eq!(darkest_shade.chroma(), shade_chroma);
                let lightest_shade = hue.lightest_rgb_for_chroma::<u64>(shade_chroma).unwrap();
                assert_approx_eq!(lightest_shade.hue().unwrap(), hue, 0xF0000);
                assert_eq!(lightest_shade.chroma_prop(), shade_chroma.into_prop());
                assert!(darkest_shade.sum() < lightest_shade.sum());
                let tint_chroma = Chroma::Tint(prop);
                let darkest_tint = hue.darkest_rgb_for_chroma::<u64>(tint_chroma).unwrap();
                assert_approx_eq!(darkest_tint.hue().unwrap(), hue, 0xF0000);
                assert_eq!(darkest_tint.chroma_prop(), tint_chroma.into_prop());
                let lightest_tint = hue.lightest_rgb_for_chroma::<u64>(tint_chroma).unwrap();
                assert_approx_eq!(lightest_tint.hue().unwrap(), hue, 0xF0000);
                assert_eq!(lightest_tint.chroma(), tint_chroma);
                assert!(darkest_tint.sum() < lightest_tint.sum());
                assert!(lightest_shade.sum() < darkest_tint.sum());
            }
        }
    }
}

//#[test]
// fn _min_max_rgb_for_chroma() {
// for (hue, expected_rgb) in Hue::PRIMARIES.iter().zip(RGB::<f64>::PRIMARIES.iter()) {
// assert_eq!(
//             hue.try_darkest_rgb_for_chroma::<f64>(Chroma::ONE),
//             Some(*expected_rgb)
//         );
//         assert_eq!(
//             hue.try_lightest_rgb_for_chroma::<f64>(Chroma::ONE),
//             Some(*expected_rgb)
//         );
//         let prop = Prop::prop_from(0.5_f64);
//         let shade_chroma = Chroma::Shade(prop);
//         let shade = hue.try_darkest_rgb_for_chroma::<u64>(shade_chroma).unwrap();
//         let tint_chroma = Chroma::Tint(prop);
//         let tint = hue.try_lightest_rgb_for_chroma::<u64>(tint_chroma).unwrap();
//         assert!(shade.value() < tint.value());
//         assert_approx_eq!(shade.chroma(), shade_chroma, Prop(0xF));
//         assert_approx_eq!(tint.chroma(), tint_chroma, Prop(0xF));
//         assert_approx_eq!(
//             shade.max_chroma_rgb(),
//             tint.max_chroma_rgb(),
//             0.0000001.into()
//         );
//     }
//     for (hue, expected_rgb) in Hue::SECONDARIES.iter().zip(RGB::<u64>::SECONDARIES.iter()) {
//         assert_eq!(
//             hue.try_darkest_rgb_for_chroma::<u64>(Chroma::ONE),
//             Some(*expected_rgb)
//         );
//         assert_eq!(
//             hue.try_lightest_rgb_for_chroma::<u64>(Chroma::ONE),
//             Some(*expected_rgb)
//         );
//         let prop = Prop::prop_from(0.5_f64);
//         let shade_chroma = Chroma::Shade(prop);
//         let shade = hue.try_darkest_rgb_for_chroma::<u64>(shade_chroma).unwrap();
//         let tint_chroma = Chroma::Tint(prop);
//         let tint = hue.try_lightest_rgb_for_chroma::<u64>(tint_chroma).unwrap();
//         assert!(shade.value() < tint.value());
//         assert_approx_eq!(shade.chroma(), shade_chroma, Prop(0xF));
//         assert_approx_eq!(tint.chroma(), tint_chroma, Prop(0xF));
//         assert_approx_eq!(
//             shade.max_chroma_rgb(),
//             tint.max_chroma_rgb(),
//             0.0000001.into()
//         );
//     }
//     for sextant in Sextant::SEXTANTS.iter() {
//         for item in SECOND_VALUES.iter() {
//             let second = Prop::prop_from(*item);
//             let hue = Hue::Sextant(SextantHue(*sextant, second));
//             assert_eq!(hue.try_darkest_rgb_for_chroma::<u64>(Chroma::ZERO), None);
//             assert_eq!(hue.try_lightest_rgb_for_chroma::<u64>(Chroma::ZERO), None);
//             for prop in _SHADE_TINT_CHROMA_PROPS.iter().map(|a| Prop::prop_from(*a)) {
//                 let shade_chroma = Chroma::Shade(prop);
//                 let shade = hue.try_darkest_rgb_for_chroma::<u64>(shade_chroma).unwrap();
//                 let tint_chroma = Chroma::Tint(prop);
//                 let tint = hue.try_lightest_rgb_for_chroma::<u64>(tint_chroma).unwrap();
//                 assert!(shade.value() < tint.value());
//                 assert_approx_eq!(shade.chroma(), shade_chroma, Prop(0xF));
//                 assert_approx_eq!(tint.chroma(), tint_chroma, Prop(0xF));
//                 assert_approx_eq!(
//                     shade.max_chroma_rgb(),
//                     tint.max_chroma_rgb(),
//                     0.000_001.into()
//                 );
//             }
//         }
//     }
// }

// #[test]
// fn try_rgb_for_sum_and_chroma_prop() {
// for hue in Hue::PRIMARIES
// .iter()
// .chain(Hue::SECONDARIES.iter())
// .chain(Hue::IN_BETWEENS.iter())
// {
// assert!(
// hue.try_rgb_for_sum_and_chroma_prop::<u64>(UFDRNum::ZERO, Prop::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma_prop::<u64>(UFDRNum::THREE, Prop::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma_prop::<u64>(UFDRNum::ZERO, Prop::ZERO)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma_prop::<u64>(UFDRNum::THREE, Prop::ZERO)
// .is_none()
// );
// for c_prop in NON_ZERO_CHROMA_PROPS
// .iter()
// .map(|item| Prop::prop_from(*item))
// {
// for sum in VALID_HUE_SUMS.iter().map(|item| UFDRNum::from(*item)) {
// if let Some(result) = hue.try_rgb_for_sum_and_chroma_prop::<u64>(sum, c_prop) {
// match result {
// Ok(rgb) => {
// assert_eq!(rgb.hue(), Some(*hue));
// assert_eq!(rgb.chroma_prop(), c_prop);
// assert_eq!(rgb.sum(), sum);
// assert_eq!(rgb, HCV::from(rgb).into_rgb());
// }
// Err(rgb) => {
// assert_approx_eq!(rgb.hue().unwrap(), *hue, 0x100);
// assert_eq!(rgb.chroma_prop(), c_prop);
// assert_eq!(rgb.sum(), sum);
// assert_eq!(rgb, HCV::from(rgb).into_rgb());
// }
// }
// } else {
// if let Some(range) = hue.sum_range_for_chroma_prop(c_prop) {
// assert!(sum < range.0 || sum > range.1);
// } else {
// assert!(c_prop == Prop::ZERO || !sum.is_hue_valid());
// }
// }
// }
// }
// }
// Now give sextant hues a good work over
// for sextant in Sextant::SEXTANTS.iter() {
// for hue in SECOND_VALUES
// .iter()
// .map(|i| Hue::Sextant(SextantHue(*sextant, Prop::prop_from(*i))))
// {
// for c_prop in NON_ZERO_CHROMA_PROPS
// .iter()
// .map(|item| Prop::prop_from(*item))
// {
// for sum in VALID_HUE_SUMS.iter().map(|item| UFDRNum::from(*item)) {
// if let Some(result) = hue.try_rgb_for_sum_and_chroma_prop::<u64>(sum, c_prop) {
// match result {
// Ok(rgb) => {
// assert_eq!(rgb.hue(), Some(hue));
// assert_eq!(rgb.chroma_prop(), c_prop);
// assert_eq!(rgb.sum(), sum);
// assert_eq!(rgb, HCV::from(rgb).into_rgb());
// }
// Err(rgb) => {
// assert_approx_eq!(rgb.hue().unwrap(), hue, 0x100000);
// assert_eq!(rgb.chroma_prop(), c_prop);
// assert_eq!(rgb.sum(), sum);
// assert_eq!(rgb, HCV::from(rgb).into_rgb());
// }
// }
// } else {
// if let Some(range) = hue.sum_range_for_chroma_prop(c_prop) {
// assert!(sum < range.0 || sum > range.1);
// } else {
// assert!(c_prop == Prop::ZERO || !sum.is_hue_valid());
// }
// }
// }
// }
// }
// }
// }
//
// #[test]
// fn try_hcv_for_sum_and_chroma_prop() {
// for hue in Hue::PRIMARIES
// .iter()
// .chain(Hue::SECONDARIES.iter())
// .chain(Hue::IN_BETWEENS.iter())
// {
// assert!(
// hue.try_hcv_for_sum_and_chroma_prop(UFDRNum::ZERO, Prop::ONE)
// .is_none()
// );
// assert!(
// hue.try_hcv_for_sum_and_chroma_prop(UFDRNum::THREE, Prop::ONE)
// .is_none()
// );
// assert!(
// hue.try_hcv_for_sum_and_chroma_prop(UFDRNum::ZERO, Prop::ZERO)
// .is_none()
// );
// assert!(
// hue.try_hcv_for_sum_and_chroma_prop(UFDRNum::THREE, Prop::ZERO)
// .is_none()
// );
// for c_prop in NON_ZERO_CHROMA_PROPS
// .iter()
// .map(|item| Prop::prop_from(*item))
// {
// for sum in VALID_HUE_SUMS.iter().map(|item| UFDRNum::from(*item)) {
// if let Some(result) = hue.try_hcv_for_sum_and_chroma_prop(sum, c_prop) {
// match result {
// Ok(hcv) => {
// assert_eq!(hcv.hue(), Some(*hue));
// assert_eq!(hcv.chroma_prop(), c_prop);
// assert_eq!(hcv.sum, sum);
// assert_eq!(hcv, hcv.into_rgb::<u64>().into_hcv());
// }
// Err(hcv) => {
// assert_approx_eq!(hcv.hue().unwrap(), *hue, 0x100);
// assert_eq!(hcv.chroma_prop(), c_prop);
// assert_eq!(hcv.sum, sum);
// assert_eq!(hcv, hcv.into_rgb::<u64>().into_hcv());
// }
// }
// } else {
// if let Some(range) = hue.sum_range_for_chroma_prop(c_prop) {
// assert!(sum < range.0 || sum > range.1);
// } else {
// assert!(c_prop == Prop::ZERO || !sum.is_hue_valid());
// }
// }
// }
// }
// }
// Now give sextant hues a good work over
// for sextant in Sextant::SEXTANTS.iter() {
// for hue in SECOND_VALUES
// .iter()
// .map(|i| Hue::Sextant(SextantHue(*sextant, Prop::prop_from(*i))))
// {
// for c_prop in NON_ZERO_CHROMA_PROPS
// .iter()
// .map(|item| Prop::prop_from(*item))
// {
// for sum in VALID_HUE_SUMS.iter().map(|item| UFDRNum::from(*item)) {
// if let Some(result) = hue.try_hcv_for_sum_and_chroma_prop(sum, c_prop) {
// match result {
// Ok(hcv) => {
// assert_eq!(hcv.hue(), Some(hue));
// assert_eq!(hcv.chroma_prop(), c_prop);
// assert_eq!(hcv.sum, sum);
// assert_eq!(hcv, hcv.into_rgb::<u64>().into_hcv());
// }
// Err(hcv) => {
// assert_approx_eq!(hcv.hue().unwrap(), hue, 0x100000);
// assert_eq!(hcv.chroma_prop(), c_prop);
// assert_eq!(hcv.sum, sum);
// assert_eq!(hcv, hcv.into_rgb::<u64>().into_hcv());
// }
// }
// } else {
// if let Some(range) = hue.sum_range_for_chroma_prop(c_prop) {
// assert!(sum < range.0 || sum > range.1);
// } else {
// assert!(c_prop == Prop::ZERO || !sum.is_hue_valid());
// }
// }
// }
// }
// }
// }
// }
//
// #[test]
// fn primary_try_rgb_for_sum_and_chroma() {
// for hue in &Hue::PRIMARIES {
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::ZERO, Chroma::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::THREE, Chroma::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::ZERO, Chroma::ZERO)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::THREE, Chroma::ZERO)
// .is_none()
// );
// for prop in NON_ZERO_CHROMA_PROPS
// .iter()
// .map(|item| Prop::prop_from(*item))
// {
// for sum in VALID_HUE_SUMS.iter().map(|item| UFDRNum::from(*item)) {
// let chroma = Chroma::from((prop, *hue, sum));
// if let Some(result) = hue.try_rgb_for_sum_and_chroma::<u64>(sum, chroma) {
// match result {
// Ok(rgb) => {
// assert_eq!(rgb.hue(), Some(*hue));
// assert_eq!(rgb.sum(), sum);
// assert_eq!(rgb.chroma(), chroma);
// assert_eq!(rgb, rgb.into_hcv().into_rgb());
// }
// Err(rgb) => {
// assert_approx_eq!(rgb.hue().unwrap(), *hue, 0x800);
// assert_eq!(rgb.sum(), sum);
// //NB: near the swap over point sum errors can cause a shift in Chroma variant
// if sum.approx_eq(&hue.sum_for_max_chroma(), Some(0x100)) {
// assert_eq!(rgb.chroma_prop(), chroma.into_prop());
// } else {
// assert_eq!(rgb.chroma(), chroma);
// }
// assert_eq!(rgb, rgb.into_hcv().into_rgb());
// }
// }
// } else {
// let range = hue.sum_range_for_chroma(chroma).unwrap();
// assert!(sum < range.0 || sum > range.1);
// }
// }
// }
// }
// }
//
// #[test]
// fn secondary_try_rgb_for_sum_and_chroma() {
// for hue in &Hue::SECONDARIES {
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::ZERO, Chroma::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::THREE, Chroma::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::ZERO, Chroma::ZERO)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::THREE, Chroma::ZERO)
// .is_none()
// );
// for prop in NON_ZERO_CHROMA_PROPS
// .iter()
// .map(|item| Prop::prop_from(*item))
// {
// for sum in VALID_HUE_SUMS.iter().map(|item| UFDRNum::from(*item)) {
// let chroma = Chroma::from((prop, *hue, sum));
// if let Some(result) = hue.try_rgb_for_sum_and_chroma::<u64>(sum, chroma) {
// match result {
// Ok(rgb) => {
// assert_eq!(rgb.hue(), Some(*hue));
// assert_eq!(rgb.sum(), sum);
// assert_eq!(rgb.chroma(), chroma);
// assert_eq!(rgb, rgb.into_hcv().into_rgb());
// }
// Err(rgb) => {
// assert_approx_eq!(rgb.hue().unwrap(), *hue, 0x100);
// assert_eq!(rgb.sum(), sum);
// //NB: near the swap over point sum errors can cause a shift in Chroma variant
// if sum.approx_eq(&hue.sum_for_max_chroma(), Some(0x100)) {
// assert_eq!(rgb.chroma_prop(), chroma.into_prop());
// } else {
// assert_eq!(rgb.chroma(), chroma);
// }
// assert_eq!(rgb, rgb.into_hcv().into_rgb());
// }
// }
// } else {
// let range = hue.sum_range_for_chroma(chroma).unwrap();
// assert!(sum < range.0 || sum > range.1);
// }
// }
// }
// }
// }
//
// #[test]
// fn general_try_rgb_for_sum_and_chroma() {
// for sextant in Sextant::SEXTANTS.iter() {
// for second in SECOND_VALUES.iter().map(|a| Prop::prop_from(*a)) {
// let sextant_hue = SextantHue(*sextant, second);
// let hue = Hue::Sextant(sextant_hue);
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::ZERO, Chroma::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::THREE, Chroma::ONE)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::ZERO, Chroma::ZERO)
// .is_none()
// );
// assert!(
// hue.try_rgb_for_sum_and_chroma::<u64>(UFDRNum::THREE, Chroma::ZERO)
// .is_none()
// );
// for prop in NON_ZERO_CHROMA_PROPS.iter().map(|a| Prop::prop_from(*a)) {
// for sum in VALID_HUE_SUMS.iter().map(|a| UFDRNum::from(*a)) {
// let chroma = Chroma::from((prop, hue, sum));
// if let Some(result) = hue.try_rgb_for_sum_and_chroma::<u64>(sum, chroma) {
// match result {
// Ok(rgb) => {
// assert_eq!(rgb.hue(), Some(hue));
// assert_eq!(rgb.sum(), sum);
// assert_eq!(rgb.chroma(), chroma);
// assert_eq!(rgb, rgb.into_hcv().into_rgb());
// }
// Err(rgb) => {
// assert_approx_eq!(rgb.hue().unwrap(), hue, 0x100000);
// assert_eq!(rgb.sum(), sum);
// NB: near the swap over point sum errors can cause a shift in Chroma variant
// if sum.approx_eq(&hue.sum_for_max_chroma(), Some(0x100)) {
// assert_eq!(rgb.chroma_prop(), chroma.into_prop());
// } else {
// assert_eq!(rgb.chroma(), chroma);
// }
// assert_eq!(rgb, rgb.into_hcv().into_rgb());
// }
// }
// } else {
// let range = hue.sum_range_for_chroma(chroma).unwrap();
// assert!(sum < range.0 || sum > range.1);
// }
// }
// }
// }
// }
// }
//
// #[test]
// fn test_hue_families() {
// assert_eq!(Hue::RED.family(), Family::Reds);
// assert_eq!(Hue::GREEN.family(), Family::Greens);
// assert_eq!(Hue::BLUE.family(), Family::Blues);
// assert_eq!(Hue::CYAN.family(), Family::Cyans);
// assert_eq!(Hue::MAGENTA.family(), Family::Magentas);
// assert_eq!(Hue::YELLOW.family(), Family::Yellows);
// assert_eq!(
// RGB([u8::MAX, u8::MAX / 4, 0]).hue().unwrap().family(),
// Family::Reds
// );
// assert_eq!(
// RGB([u8::MAX, u8::MAX / 4 * 3, 0]).hue().unwrap().family(),
// Family::Yellows
// );
// assert_eq!(
// RGB([u8::MAX, 0, u8::MAX / 4]).hue().unwrap().family(),
// Family::Reds
// );
// assert_eq!(
// RGB([u8::MAX, 0, u8::MAX / 4 * 3]).hue().unwrap().family(),
// Family::Magentas
// );
// assert_eq!(
// RGB([0, u8::MAX, u8::MAX / 4]).hue().unwrap().family(),
// Family::Greens
// );
// assert_eq!(
// RGB([0, u8::MAX, u8::MAX / 4 * 3]).hue().unwrap().family(),
// Family::Cyans
// );
// assert_eq!(
// RGB([u8::MAX / 4, u8::MAX, 0]).hue().unwrap().family(),
// Family::Greens
// );
// assert_eq!(
// RGB([u8::MAX / 4 * 3, u8::MAX, 0]).hue().unwrap().family(),
// Family::Yellows
// );
// assert_eq!(
// RGB([0, u8::MAX / 4, u8::MAX]).hue().unwrap().family(),
// Family::Blues
// );
// assert_eq!(
// RGB([0, u8::MAX / 4 * 3, u8::MAX]).hue().unwrap().family(),
// Family::Cyans
// );
// assert_eq!(
// RGB([u8::MAX / 4, 0, u8::MAX]).hue().unwrap().family(),
// Family::Blues
// );
// assert_eq!(
// RGB([u8::MAX / 4 * 3, 0, u8::MAX]).hue().unwrap().family(),
// Family::Magentas
// );
// }
//
