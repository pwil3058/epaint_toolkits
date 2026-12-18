// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{HCV, IntoHCV, IntoRGB, LightLevel, RGB};
use iced::Color;

use crate::{ColourMathFrom, FromColourMath};

impl<L: LightLevel> FromColourMath<RGB<L>> for Color {
    fn from_cm(rgb: RGB<L>) -> Self {
        let [r, g, b] = rgb.into_rgb::<u8>().0;
        Color::from_rgb8(r, g, b)
    }
}

impl FromColourMath<HCV> for Color {
    fn from_cm(hcv: HCV) -> Self {
        let [r, g, b] = hcv.into_rgb::<u8>().0;
        Color::from_rgb8(r, g, b)
    }
}

impl ColourMathFrom<Color> for RGB<u8> {
    fn cm_from(color: Color) -> Self {
        let rgba = color.into_rgba8();
        RGB([rgba[0], rgba[1], rgba[2]])
    }
}

impl ColourMathFrom<Color> for HCV {
    fn cm_from(color: Color) -> Self {
        RGB::<u8>::cm_from(color).into_hcv()
    }
}
