// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use approximately_equal::assert_approx_eq;

use crate::fixed_denominator_rational_numbers::{self::*, debug::ApproxEq};

#[test]
fn sqrt_2() {
    assert_eq!(f64::from(FDRNum::SQRT_2), std::f64::consts::SQRT_2);
    assert_eq!(f64::from(UFDRNum::SQRT_2), std::f64::consts::SQRT_2);
}

#[test]
fn ufdrn_mul() {
    for [lhs, rhs] in &[
        [1.1_f64, 3.0],
        [0.0, 0.3],
        [1.024, 0.5],
        [0.18, 0.5],
        [3000.0, 0.02],
        [1.0, 1.001],
        [25.0, 5.0],
    ] {
        let expected = UFDRNum::from(lhs * rhs);
        let result = UFDRNum::from(*lhs) * UFDRNum::from(*rhs);
        assert_approx_eq!(result, expected, 0x5b00);
    }
}

#[test]
fn ufdrn_div() {
    for [lhs, rhs] in &[
        [1.1_f64, 3.0],
        [0.0, 0.3],
        [1.024, 0.5],
        [0.18, 0.5],
        [3000.0, 0.02],
        [1.0, 1.001],
        [25.0, 5.0],
    ] {
        let expected = UFDRNum::from(lhs / rhs);
        let result = UFDRNum::from(*lhs) / UFDRNum::from(*rhs);
        assert_approx_eq!(result, expected, 0x1000);
        let go_back = result * UFDRNum::from(*rhs);
        assert_approx_eq!(go_back, UFDRNum::from(*lhs), 0x2);
    }
}

#[test]
fn ufdrn_add() {
    for [a, b] in &[
        [0.0f64, 0.3],
        [0.024, 0.5],
        [0.18, 0.5],
        [0.5, 0.8],
        [1.5, 0.6],
    ] {
        let expected = UFDRNum::from(a + b);
        let result = UFDRNum::from(*a) + UFDRNum::from(*b);
        assert_approx_eq!(result, expected, 0x801);
        assert_approx_eq!(f64::from(result), &(a + b));
    }
}

#[test]
fn ufdrn_sub() {
    for [a, b] in &[
        [0.5f64, 0.3],
        [0.524, 0.5],
        [0.18, 0.15],
        [0.5, 0.08],
        [1.2, 1.1],
    ] {
        let expected = UFDRNum::from(a - b);
        let result = UFDRNum::from(*a) - UFDRNum::from(*b);
        assert_approx_eq!(result, expected, 0x150);
        assert_approx_eq!(f64::from(result), &(a - b));
    }
}

#[test]
fn ufdrn_div_u8() {
    for (a, b) in &[(0.9_f64, 3u32), (0.6, 2), (0.3, 2)] {
        let expected = UFDRNum::from(*a / *b as f64);
        let result = UFDRNum::from(*a) / *b;
        assert_approx_eq!(result, expected, 0x5000);
        assert_approx_eq!(f64::from(result), &(a / *b as f64),);
    }
}

#[test]
fn composition() {
    for a in &[0.001_f64, 0.05] {
        let prop = Prop::prop_from(*a);
        {
            let b = &0.001_f64;
            let second = Prop::prop_from(*b);
            let left = UFDRNum::THREE - (UFDRNum::TWO - second) * prop;
            let right = UFDRNum::THREE + second * prop - prop * 2;
            assert!(left > right);
            assert_approx_eq!(left, right);
        }
    }
}

#[test]
fn prop_mul() {
    for [a, b] in &[[0.0f64, 0.3], [0.024, 0.5], [0.8, 0.5]] {
        let expected = Prop::prop_from(a * b);
        let result = Prop::prop_from(*a) * Prop::prop_from(*b);
        assert_approx_eq!(result, expected, 0xA);
        assert_approx_eq!(f64::from_prop(result), &(a * b));
    }
}

#[test]
fn prop_mul_u8() {
    for (a, b) in &[(0.9_f64, 3_u8), (0.6, 2), (0.3, 2)] {
        let expected = UFDRNum::from(*a * *b as f64);
        let result = Prop::prop_from(*a) * *b;
        assert_approx_eq!(result, expected, 0x801);
        assert_approx_eq!(f64::from(result), &(a * *b as f64));
    }
}

#[test]
fn prop_div() {
    for [a, b] in &[[0.0f64, 0.3], [0.024, 0.5], [0.18, 0.5], [0.004, 0.6]] {
        let expected = UFDRNum::from(a / b);
        let result = Prop::prop_from(*a) / Prop::prop_from(*b);
        assert_approx_eq!(result, expected);
        assert_approx_eq!(f64::from(result), (a / b));
        let go_back = result * Prop::prop_from(*b);
        assert_approx_eq!(go_back, UFDRNum::from(*a));
    }
}

#[test]
fn prop_add() {
    for [a, b] in &[
        [0.0f64, 0.3],
        [0.024, 0.5],
        [0.18, 0.5],
        [0.5, 0.8],
        [0.9, 0.04],
    ] {
        let expected = UFDRNum::from(a + b);
        let result = Prop::prop_from(*a) + Prop::prop_from(*b);
        assert_approx_eq!(result, expected, 0x5000);
        assert_approx_eq!(f64::from(result), &(a + b));
    }
}

#[test]
fn prop_sub() {
    for [a, b] in &[[0.5f64, 0.3], [0.524, 0.5], [0.18, 0.15], [0.5, 0.08]] {
        let expected = Prop::prop_from(a - b);
        let result = Prop::prop_from(*a) - Prop::prop_from(*b);
        assert_approx_eq!(result, expected, 0x101);
        assert_approx_eq!(f64::from_prop(result), &(a - b));
    }
}

#[test]
fn from_fraction() {
    assert_approx_eq!(Prop::from([1, 2]), Prop::HALF);
}

#[test]
fn from_unsigned() {
    assert_eq!(Prop::prop_from(u32::MAX), Prop::ONE);
    assert_eq!(Prop::prop_from(u8::MAX / 2), Prop::from([127, 255]));
}
