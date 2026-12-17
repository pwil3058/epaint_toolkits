// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui::Color32;

use colour_math::fixed_denominator_rational_numbers::{IntoProp, Prop};
use colour_math::{HCV, IntoHCV, IntoRGB, LightLevel, RGB};
use colour_math_beigui::ColouredLabel;

use crate::FromColourMath;

impl FromColourMath<ColouredLabel> for (&'static str, Color32) {
    fn from_cm(label: ColouredLabel) -> (&'static str, Color32) {
        (label.label, label.colour.into_color32())
    }
}

pub trait IntoColor32: Sized + Copy {
    fn into_color32(self) -> Color32;
}

pub trait Color32From<T: Sized + Copy> {
    fn color32_from(arg: T) -> Color32;
}

impl<T: IntoColor32> Color32From<T> for Color32 {
    fn color32_from(arg: T) -> Self {
        arg.into_color32()
    }
}

impl<L: LightLevel> IntoColor32 for RGB<L> {
    fn into_color32(self) -> Color32 {
        let (red, green, blue) = self.into_rgb::<u8>().into();
        Color32::from_rgb(red, green, blue)
    }
}

impl IntoColor32 for HCV {
    fn into_color32(self) -> Color32 {
        self.into_rgb::<u8>().into_color32()
    }
}

pub trait IntoCmRGB {
    fn into_cm_rgb<L: LightLevel>(self) -> RGB<L>;
}

pub trait CmRGBFrom<T, L: LightLevel> {
    fn cm_rgb_from(arg: T) -> RGB<L>;
}

impl<T: IntoCmRGB, L: LightLevel> CmRGBFrom<T, L> for RGB<L> {
    fn cm_rgb_from(arg: T) -> RGB<L> {
        arg.into_cm_rgb()
    }
}

impl IntoCmRGB for Color32 {
    fn into_cm_rgb<L: LightLevel>(self) -> RGB<L> {
        TryInto::<[Prop; 3]>::try_into(
            self.to_array()
                .iter()
                .take(3)
                .map(|u| u.into_prop())
                .collect::<Vec<_>>(),
        )
        .unwrap()
        .into_rgb()
    }
}

pub trait IntoCmHCV: Sized + Copy {
    fn into_cm_hcv(self) -> HCV;
}

pub trait CmHCVFrom<T: Sized + Copy> {
    fn cm_hcv_from(arg: T) -> HCV;
}

impl<T: IntoCmHCV> CmHCVFrom<T> for HCV {
    fn cm_hcv_from(arg: T) -> HCV {
        arg.into_cm_hcv()
    }
}

impl IntoCmHCV for Color32 {
    fn into_cm_hcv(self) -> HCV {
        self.into_cm_rgb::<Prop>().into_hcv()
    }
}

// pub trait Depuis<T: Copy>: Sized {
// fn depuis(arg: T) -> Self;
// }
//
// pub trait Dedans<T: Copy>: Sized {
// fn dedans(self) -> T;
// }
//
// impl<K: Copy, T: Depuis<K> + Copy> Dedans<T> for K {
// fn dedans(self) -> T {
// T::depuis(self)
// }
// }
//
// impl<L: LightLevel> Depuis<Color32> for RGB<L> {
// fn depuis(color: Color32) -> Self {
// let (red, green, blue, _) = color.to_tuple();
// let colour: RGB<u8> = [red, green, blue].into();
// colour.into_rgb::<L>()
// }
// }
//
// impl<L: LightLevel> Depuis<RGB<L>> for Color32 {
// fn depuis(arg: RGB<L>) -> Self {
// let (red, green, blue) = arg.into_rgb::<u8>().into();
// Self::from_rgb(red, green, blue)
// }
// }
//
// impl Depuis<Color32> for HCV {
// fn depuis(arg: Color32) -> Self {
// RGB::<u64>::depuis(arg).into_hcv()
// }
// }
//
// impl Depuis<HCV> for Color32 {
// fn depuis(arg: HCV) -> Self {
// arg.into_rgb::<u8>().dedans()
// }
// }
//
// #[cfg(test)]
// mod colour_conversioon_tests {
// use super::*;
// use colour_math::{HCV, HueConstants, RGB};
// use eframe::egui::Color32;
//
// #[test]
// fn from_colour32_to_rgb() {
// assert_eq!(RGB::<u16>::depuis(Color32::MAGENTA), RGB::<u16>::MAGENTA);
// assert_eq!(RGB::<u32>::CYAN, Color32::CYAN.dedans());
// }
//
// #[test]
// fn from_rgb_to_color32() {
// assert_eq!(Color32::depuis(RGB::<u16>::MAGENTA), Color32::MAGENTA);
// assert_eq!(Color32::YELLOW, RGB::<u32>::YELLOW.dedans());
// }
//
// #[test]
// fn from_colour32_to_hcv() {
// assert_eq!(HCV::depuis(Color32::MAGENTA), HCV::MAGENTA);
// assert_eq!(HCV::CYAN, Color32::CYAN.dedans());
// }
//
// #[test]
// fn from_hcv_to_color32() {
// assert_eq!(Color32::depuis(HCV::MAGENTA), Color32::MAGENTA);
// assert_eq!(Color32::YELLOW, HCV::YELLOW.dedans());
// }
// }
