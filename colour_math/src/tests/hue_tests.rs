// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crate::{
    Angle, Family, Hue, HueConstants, Param, RGB, RGBConstants, Sextant, Warmth,
    fixed_denominator_rational_numbers::{
        AsProportion, IntoProp, NumberConstants, Prop, UFDRNum, debug::ApproxEq,
    },
};
use approximately_equal::assert_approx_eq;

#[test]
fn primary_and_secondary_boundary_equality() {
    // Primaries share Param::ZERO across two adjacent sextants
    assert_eq!(
        Hue {
            sextant: Sextant::RedGreen,
            param: Param::ZERO
        },
        Hue {
            sextant: Sextant::RedBlue,
            param: Param::ZERO
        }
    );
    assert_eq!(
        Hue {
            sextant: Sextant::GreenRed,
            param: Param::ZERO
        },
        Hue {
            sextant: Sextant::GreenBlue,
            param: Param::ZERO
        }
    );
    assert_eq!(
        Hue {
            sextant: Sextant::BlueGreen,
            param: Param::ZERO
        },
        Hue {
            sextant: Sextant::BlueRed,
            param: Param::ZERO
        }
    );

    // Secondaries share Param::ONE across two adjacent sextants
    assert_eq!(
        Hue {
            sextant: Sextant::RedGreen,
            param: Param::ONE
        },
        Hue {
            sextant: Sextant::GreenRed,
            param: Param::ONE
        }
    );
    assert_eq!(
        Hue {
            sextant: Sextant::GreenBlue,
            param: Param::ONE
        },
        Hue {
            sextant: Sextant::BlueGreen,
            param: Param::ONE
        }
    );
    assert_eq!(
        Hue {
            sextant: Sextant::RedBlue,
            param: Param::ONE
        },
        Hue {
            sextant: Sextant::BlueRed,
            param: Param::ONE
        }
    );

    // Different primaries/secondaries must not be equal
    assert_ne!(Hue::RED, Hue::GREEN);
    assert_ne!(Hue::YELLOW, Hue::CYAN);
    assert_ne!(Hue::RED_YELLOW, Hue::RED_MAGENTA);
}

#[test]
fn hue_ordering_within_and_across_sextants() {
    // Descending param sextants (GreenRed, RedBlue, BlueGreen) vs ascending (GreenBlue, RedGreen, BlueRed)
    assert!(Hue::RED < Hue::RED_YELLOW);
    assert!(Hue::RED_YELLOW < Hue::YELLOW);
    assert!(Hue::YELLOW < Hue::GREEN_YELLOW);
    assert!(Hue::GREEN_YELLOW < Hue::GREEN);
    assert!(Hue::GREEN < Hue::GREEN_CYAN);
    assert!(Hue::GREEN_CYAN < Hue::CYAN);

    assert!(Hue::BLUE > Hue::BLUE_CYAN);
    assert!(Hue::BLUE < Hue::BLUE_MAGENTA);
    assert!(Hue::BLUE_MAGENTA < Hue::MAGENTA);
    assert!(Hue::MAGENTA < Hue::RED_MAGENTA);
    assert!(Hue::RED_MAGENTA < Hue::RED);
}

#[test]
fn rgb_to_sextant_and_hue_conversions() {
    // Greys must fail with Err
    assert!(Sextant::try_from(RGB::<u8>::BLACK).is_err());
    assert!(Sextant::try_from(RGB::<u8>::WHITE).is_err());
    assert!(Sextant::try_from(RGB::<u8>::MEDIUM_GREY).is_err());
    assert!(Hue::try_from(RGB::<u8>::MEDIUM_GREY).is_err());

    // All 12 canonical hues round-trip cleanly from RGB<Prop>
    let pairs = [
        (RGB::<Prop>::RED, Hue::RED),
        (RGB::<Prop>::GREEN, Hue::GREEN),
        (RGB::<Prop>::BLUE, Hue::BLUE),
        (RGB::<Prop>::CYAN, Hue::CYAN),
        (RGB::<Prop>::MAGENTA, Hue::MAGENTA),
        (RGB::<Prop>::YELLOW, Hue::YELLOW),
        (RGB::<Prop>::RED_YELLOW, Hue::RED_YELLOW),
        (RGB::<Prop>::GREEN_YELLOW, Hue::GREEN_YELLOW),
        (RGB::<Prop>::RED_MAGENTA, Hue::RED_MAGENTA),
        (RGB::<Prop>::BLUE_MAGENTA, Hue::BLUE_MAGENTA),
        (RGB::<Prop>::GREEN_CYAN, Hue::GREEN_CYAN),
        (RGB::<Prop>::BLUE_CYAN, Hue::BLUE_CYAN),
    ];
    for (rgb, expected_hue) in pairs {
        assert_eq!(Hue::try_from(rgb), Ok(expected_hue));
    }

    // Interior unsaturated colours across all 6 sextants
    let interior = [
        ([200u8, 120, 50], Sextant::RedGreen),
        ([120u8, 200, 50], Sextant::GreenRed),
        ([50u8, 200, 120], Sextant::GreenBlue),
        ([50u8, 120, 200], Sextant::BlueGreen),
        ([120u8, 50, 200], Sextant::BlueRed),
        ([200u8, 50, 120], Sextant::RedBlue),
    ];
    for (channels, expected_sextant) in interior {
        let rgb = RGB::<u8>::from(channels);
        let hue = Hue::try_from(rgb).expect("chromatic RGB should yield Hue");
        assert_eq!(hue.sextant, expected_sextant);
        assert!(hue.param > Param::ZERO && hue.param < Param::ONE);
    }
}

#[test]
fn angle_round_trip_and_rotation_arithmetic() {
    let sample_hues = [
        Hue::RED,
        Hue::RED_YELLOW,
        Hue::YELLOW,
        Hue::GREEN_YELLOW,
        Hue::GREEN,
        Hue::GREEN_CYAN,
        Hue::CYAN,
        Hue::BLUE_CYAN,
        Hue::BLUE,
        Hue::BLUE_MAGENTA,
        Hue::MAGENTA,
        Hue::RED_MAGENTA,
        Hue {
            sextant: Sextant::RedGreen,
            param: Param(0.25.into_prop()),
        },
        Hue {
            sextant: Sextant::BlueRed,
            param: Param(0.75.into_prop()),
        },
    ];

    for hue in sample_hues {
        let angle = hue.angle();
        let reconstructed = Hue::from(angle);
        assert_approx_eq!(hue, reconstructed, 50);
    }

    // Rotation addition/subtraction across 0/360 seam
    let step = Angle::from(30.0);
    assert_approx_eq!(Hue::RED + step, Hue::RED_YELLOW, 50);
    assert_approx_eq!(Hue::RED - step, Hue::RED_MAGENTA, 50);
    assert_approx_eq!((Hue::CYAN + Angle::from(180.0)), Hue::RED, 1000);
}

#[test]
fn param_and_hue_sum_chroma_bounds() {
    let params = [
        Param::ZERO,
        Param(0.25.into_prop()),
        Param::HALF,
        Param(0.75.into_prop()),
        Param::ONE,
    ];

    for param in params {
        let hue = Hue {
            sextant: Sextant::RedGreen,
            param,
        };
        let c = 0.4.into_prop();
        let (min_s, max_s) = hue
            .sum_range_for_chroma_prop(c)
            .expect("non-zero chroma has sum range");
        assert!(min_s <= max_s);
        assert!(hue.sum_in_chroma_prop_range(min_s, c));
        assert!(hue.sum_in_chroma_prop_range(max_s, c));
        assert!(!hue.sum_in_chroma_prop_range(UFDRNum::ZERO, c));

        // Max chroma computed for various sums must never violate sum >= min_sum(max_c)
        for sum_f in [0.1, 0.5, 1.0, 1.5, 2.0, 2.5, 2.9] {
            let sum = UFDRNum::from(sum_f);
            let max_c = param.max_chroma_prop_for_sum(sum);
            assert!(sum >= param.min_sum_for_chroma_prop(max_c));
        }
    }

    assert_eq!(Hue::RED.min_sum_for_chroma_prop(Prop::ZERO), None);
    assert_eq!(Hue::RED.max_sum_for_chroma_prop(Prop::ZERO), None);
}

#[test]
fn warmth_and_family_classification() {
    assert_eq!(Hue::RED.warmth(), Warmth::RED);
    assert_eq!(Hue::BLUE.warmth(), Warmth::BLUE);
    assert_eq!(Hue::GREEN.warmth(), Warmth::BLUE);
    assert_approx_eq!(Hue::YELLOW.warmth(), Warmth::RED - Warmth::ONE_THIRD, 10);

    assert_eq!(Hue::RED.family(), Family::Reds);
    assert_eq!(Hue::YELLOW.family(), Family::Yellows);
    assert_eq!(Hue::GREEN.family(), Family::Greens);
    assert_eq!(Hue::CYAN.family(), Family::Cyans);
    assert_eq!(Hue::BLUE.family(), Family::Blues);
    assert_eq!(Hue::MAGENTA.family(), Family::Magentas);
}
