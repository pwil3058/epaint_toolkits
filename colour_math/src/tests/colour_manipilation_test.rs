// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crate::{
    Angle, Chroma, ColourAttributes, Family, HCV, Hue, HueConstants, IntoRGB, MutableColour,
    OrderedTriplet, Outcome, Param, PropInto, RGB, RGBConstants, Sextant, Warmth,
    fixed_denominator_rational_numbers::{
        AsProportion, IntoProp, NumberConstants, Prop, UFDRNum, debug::ApproxEq,
    },
};
use approximately_equal::assert_approx_eq;

fn assert_valid_triplet(ot: OrderedTriplet) {
    assert!(ot.is_valid(), "invalid ordering: {ot:?}");
    assert!(ot.first() >= ot.second() && ot.second() >= ot.third());
}

// ============================================================================
// 1. OrderedTriplet Invariants & Boundary Transitions
// ============================================================================

#[test]
fn ordered_triplet_construction_and_conversions() {
    let ot = OrderedTriplet::from([Prop::ONE_QUARTER, Prop::THREE_QUARTERS, Prop::HALF]);
    assert_valid_triplet(ot);
    assert_eq!(ot, [Prop::THREE_QUARTERS, Prop::HALF, Prop::ONE_QUARTER]);
    assert!(!ot.is_grey());
    assert_approx_eq!(ot.chroma_prop(), Prop::HALF, 100);
    assert_eq!(ot.sextant_param(), Some(Param::HALF));

    // All 6 sextant permutations map back to the exact same OrderedTriplet
    for sextant in [
        Sextant::BlueGreen,
        Sextant::BlueRed,
        Sextant::RedBlue,
        Sextant::RedGreen,
        Sextant::GreenRed,
        Sextant::GreenBlue,
    ] {
        let rgb_props = ot.to_rgb_ordered_triplet(sextant);
        assert_eq!(OrderedTriplet::from(rgb_props), ot);
    }

    assert!(OrderedTriplet::BLACK.is_grey());
    assert!(OrderedTriplet::WHITE.is_grey());
    assert_eq!(OrderedTriplet::BLACK.chroma(), None);
    assert_eq!(OrderedTriplet::BLACK.sextant_param(), None);
}

#[test]
fn ordered_triplet_value_clamped_vs_accommodated() {
    let delta_small = 0.05.into_prop();
    let delta_huge = 0.95.into_prop();

    // Pure primary [1.0, 0.0, 0.0]: already at min_sum for chroma=1.0, has headroom to increase
    let primary = OrderedTriplet::from([Prop::ONE, Prop::ZERO, Prop::ZERO]);
    assert_eq!(primary.decr_value(delta_small, true), Outcome::NoChange);
    match primary.decr_value(delta_small, false) {
        Outcome::Accommodated(res) => {
            assert_valid_triplet(res);
            assert!(res.chroma_prop() < Prop::ONE);
            assert_eq!(res.third(), Prop::ZERO);
        }
        other => panic!("expected Accommodated, got {other:?}"),
    }

    // Pure primary [1.0, 0.0, 0.0]: already at max_sum for chroma=1.0 -> NoChange when clamped
    assert_eq!(primary.incr_value(delta_huge, true), Outcome::NoChange);
    assert_eq!(
        primary.incr_value(delta_huge, false),
        Outcome::Accommodated(OrderedTriplet::WHITE)
    );
    assert_eq!(
        primary.incr_value(delta_huge, false),
        Outcome::Accommodated(OrderedTriplet::WHITE)
    );

    // Interior colour [0.7, 0.5, 0.3]: normal steps return Outcome::Ok and preserve chroma & param
    let interior = OrderedTriplet::from([0.7.into_prop(), 0.5.into_prop(), 0.3.into_prop()]);
    let orig_c = interior.chroma_prop();
    let orig_p = interior.sextant_param();

    if let Outcome::Ok(up) = interior.incr_value(delta_small, true) {
        assert_valid_triplet(up);
        assert_approx_eq!(up.chroma_prop(), orig_c, 5);
        assert_eq!(up.sextant_param(), orig_p);
    } else {
        panic!("expected Outcome::Ok on interior incr_value");
    }

    if let Outcome::Ok(down) = interior.decr_value(delta_small, true) {
        assert_valid_triplet(down);
        assert_approx_eq!(down.chroma_prop(), orig_c, 5);
        assert_eq!(down.sextant_param(), orig_p);
    } else {
        panic!("expected Outcome::Ok on interior decr_value");
    }

    // Zero delta or already at limits returns NoChange
    assert_eq!(interior.incr_value(Prop::ZERO, true), Outcome::NoChange);
    assert_eq!(interior.decr_value(Prop::ZERO, false), Outcome::NoChange);
    assert_eq!(
        OrderedTriplet::BLACK.decr_value(delta_small, false),
        Outcome::NoChange
    );
    assert_eq!(
        OrderedTriplet::WHITE.incr_value(delta_small, false),
        Outcome::NoChange
    );
}

#[test]
fn ordered_triplet_chroma_clamped_vs_accommodated() {
    let delta = 0.05.into_prop();
    let huge = 0.95.into_prop();

    // Near-white tint [0.95, 0.90, 0.85]: low chroma ceiling at fixed sum
    let near_white = OrderedTriplet::from([0.95.into_prop(), 0.90.into_prop(), 0.85.into_prop()]);
    match near_white.incr_chroma(huge, true) {
        Outcome::Clamped(res) => {
            assert_valid_triplet(res);
            assert_approx_eq!(res.first(), Prop::ONE);
            assert_approx_eq!(res.sum(), near_white.sum(), 5);
        }
        other => panic!("expected Clamped, got {other:?}"),
    }
    match near_white.incr_chroma(huge, false) {
        Outcome::Accommodated(res) => {
            assert_valid_triplet(res);
            assert_eq!(res.chroma_prop(), Prop::ONE);
            assert_eq!(res.first(), Prop::ONE);
        }
        other => panic!("expected Accommodated, got {other:?}"),
    }

    // Decreasing chroma past zero clamps/accommodates to achromatic grey with same sum
    let interior = OrderedTriplet::from([0.7.into_prop(), 0.5.into_prop(), 0.3.into_prop()]);
    match interior.decr_chroma(huge, true) {
        Outcome::Clamped(res) => {
            assert_valid_triplet(res);
            assert!(res.is_grey());
            assert_approx_eq!(res.sum(), interior.sum(), 5);
        }
        other => panic!("expected Clamped grey, got {other:?}"),
    }

    // Pure black/white with clamp=true cannot gain chroma
    assert_eq!(
        OrderedTriplet::BLACK.incr_chroma(delta, true),
        Outcome::NoChange
    );
    assert_eq!(
        OrderedTriplet::WHITE.incr_chroma(delta, true),
        Outcome::NoChange
    );
}

// ============================================================================
// 2. MutableColour Sextant Preservation, Grey Recovery & Rotation
// ============================================================================

#[test]
fn mutable_colour_grey_recovery_and_rotation_seams() {
    let start_rgb = RGB::<u8>::from([40, 180, 220]); // BlueGreen sextant
    let mc = MutableColour::from(start_rgb);
    assert_eq!(mc.sextant, Sextant::BlueGreen);
    assert_eq!(mc.into_rgb::<u8>(), start_rgb);

    // Drain chroma to grey, then recover chroma using saved sextant
    let grey_mc = mc.decr_chroma(Prop::ONE, false).unwrap();
    assert!(grey_mc.is_grey());
    assert_eq!(grey_mc.hue(), None);

    let recovered = grey_mc
        .incr_chroma(0.2.into_prop(), true, mc.sextant)
        .unwrap();
    assert!(!recovered.is_grey());
    assert_eq!(recovered.sextant, Sextant::BlueGreen);

    // Rotating saturated Red toward Yellow crosses min_sum boundary:
    // Clamped must lower chroma to fit sum=1.0; Accommodated must raise sum to keep chroma=1.0
    let red_mc = MutableColour::from(RGB::<Prop>::RED);
    let rot_clamped = red_mc.rotate(Angle::from(30.0), true);
    match rot_clamped {
        Outcome::Clamped(res) => {
            assert_valid_triplet(res.ordered_triplet);
            assert_approx_eq!(res.sum(), UFDRNum::ONE, 10);
            assert!(res.chroma_prop() < Prop::ONE);
        }
        other => panic!("expected Clamped on saturated primary rotation, got {other:?}"),
    }

    let rot_accomm = red_mc.rotate(Angle::from(30.0), false);
    match rot_accomm {
        Outcome::Accommodated(res) => {
            assert_valid_triplet(res.ordered_triplet);
            assert_eq!(res.chroma_prop(), Prop::ONE);
            assert_approx_eq!(res.hue().unwrap(), Hue::RED_YELLOW, 50);
        }
        other => panic!("expected Accommodated on saturated primary rotation, got {other:?}"),
    }

    // Rotating a grey is a no-op
    assert_eq!(grey_mc.rotate(Angle::from(45.0), false), Outcome::NoChange);
}

// ============================================================================
// 3. HCV Validity, Constants, Conversions & Angle Arithmetic
// ============================================================================

#[test]
fn hcv_constants_validity_and_conversions() {
    let all_constants = [
        HCV::RED,
        HCV::GREEN,
        HCV::BLUE,
        HCV::CYAN,
        HCV::MAGENTA,
        HCV::YELLOW,
        HCV::BLUE_CYAN,
        HCV::BLUE_MAGENTA,
        HCV::RED_MAGENTA,
        HCV::RED_YELLOW,
        HCV::GREEN_YELLOW,
        HCV::GREEN_CYAN,
        HCV::WHITE,
        HCV::LIGHT_GREY,
        HCV::MEDIUM_GREY,
        HCV::DARK_GREY,
        HCV::BLACK,
    ];

    for c in all_constants {
        assert!(c.is_valid(), "HCV constant failed is_valid(): {c:?}");
        let rgb = c.into_rgb::<Prop>();
        let round_trip = HCV::from(rgb);
        assert_approx_eq!(c.sum(), round_trip.sum(), 10);
        assert_approx_eq!(c.chroma_prop(), round_trip.chroma_prop(), 10);
        assert_eq!(c.hue(), round_trip.hue());
    }

    // Grey attributes
    let grey = HCV::new_grey(0.4.into_prop().prop_into());
    assert!(grey.is_valid());
    assert!(grey.is_grey());
    assert_eq!(grey.family(), None);
    assert_eq!(grey.hue_angle(), None);
    assert_eq!(grey.warmth(), Warmth::HALF);

    // Chromatic attributes & Add/Sub Angle
    assert_eq!(HCV::RED.family(), Some(Family::Reds));
    let shifted = HCV::RED + Angle::from(60.0);
    assert_approx_eq!(shifted.hue().unwrap(), Hue::YELLOW, 50);
    let back = shifted - Angle::from(60.0);
    assert_approx_eq!(back.hue().unwrap(), Hue::RED, 5000);
}
