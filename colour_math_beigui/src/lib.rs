// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.
use std::ops::{Add, AddAssign, Mul, Sub};

use colour_math::fixed_denominator_rational_numbers::{FDRNum, NumberConstants, Prop, UFDRNum};

use colour_math::{Colour, angle::Angle, hcv::HCV};

pub mod attr_display;
pub mod colour_editor;
pub mod colour_manipulator;
pub mod coloured_block;
pub mod hex_entry;
pub mod hue_wheel;
pub mod rgb_hex_entry;
pub mod screen_sampler;
pub mod widgets;

pub use crate::{
    attr_display::{
        ChromaCAD, ColourAttributeDisplay, ColourAttributeDisplayIfce, ColourAttributeType,
        ColourAttributesDisplay, DrawAll, GreynessCAD, HueCAD, ValueCAD, WarmthCAD,
    },
    colour_editor::*,
    colour_manipulator::*,
    coloured_block::*,
    hex_entry::HexEntry,
    hue_wheel::{
        ColouredShape, Graticule, HueWheel, MakeColouredShape, Proximity, Shape, ShapeConsts, Zoom,
    },
    rgb_hex_entry::*,
    widgets::*,
};

#[derive(Debug, Default, Clone)]
pub struct Image {
    pub width: usize,
    pub bytes: Vec<u8>,
    pub has_alpha: bool,
}

impl Image {
    pub fn bytes_per_pixel(&self) -> usize {
        match self.has_alpha {
            true => 4,
            false => 3,
        }
    }

    pub fn height(&self) -> usize {
        let width = self.width * self.bytes_per_pixel();
        debug_assert!(self.bytes.len() % width == 0 && self.bytes.len() >= width);
        self.bytes.len() / self.width
    }

    pub fn dimensions(&self) -> [usize; 2] {
        [self.width, self.height()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    pub x: FDRNum,
    pub y: FDRNum,
}

impl Point {
    pub fn hypot(self) -> UFDRNum {
        let arg = self.x * self.x + self.y * self.y;
        arg.sqrt().into()
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x.add(rhs.x),
            y: self.y.add(rhs.y),
        }
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x.sub(rhs.x),
            y: self.y.sub(rhs.y),
        }
    }
}

impl Mul<UFDRNum> for Point {
    type Output = Self;

    fn mul(self, uscale: UFDRNum) -> Self {
        let scale: FDRNum = uscale.into();
        Self {
            x: self.x.mul(scale),
            y: self.y.mul(scale),
        }
    }
}

impl From<[FDRNum; 2]> for Point {
    fn from(array: [FDRNum; 2]) -> Self {
        Self {
            x: array[0],
            y: array[1],
        }
    }
}

impl From<(Angle, UFDRNum)> for Point {
    fn from((angle, radius): (Angle, UFDRNum)) -> Self {
        Self {
            x: FDRNum::from(radius) * angle.cos(),
            y: FDRNum::from(radius) * angle.sin(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size {
    pub width: UFDRNum,
    pub height: UFDRNum,
}

impl Size {
    pub fn centre(&self) -> Point {
        [(self.width / 2u8).into(), (self.height / 2u8).into()].into()
    }
}

impl From<[UFDRNum; 2]> for Size {
    fn from(array: [UFDRNum; 2]) -> Self {
        Self {
            width: array[0],
            height: array[1],
        }
    }
}

/// Direction in which to draw isosceles triangle
pub enum Dirn {
    Down,
    Up,
    Right,
    Left,
}

pub enum TextPosn {
    TopLeftCorner(Point),
    TopRightCorner(Point),
    BottomLeftCorner(Point),
    BottomRightCorner(Point),
    Centre(Point),
}

pub trait Canvas {
    fn size(&self) -> Size;

    fn set_background_colour(&self, colour: &impl Colour);
}

pub trait Draw: Canvas {
    fn set_fill_colour(&self, colour: &impl Colour);
    fn set_line_colour(&self, colour: &impl Colour);
    fn set_text_colour(&self, colour: &impl Colour);

    fn set_line_width(&self, width: UFDRNum);

    fn draw_line(&self, line: &[Point]);
    fn draw_text(&self, text: &str, posn: TextPosn, font_size: UFDRNum);
    fn draw_polygon(&self, polygon: &[Point], fill: bool);

    fn paint_linear_gradient(&self, posn: Point, size: Size, colour_stops: &[(HCV, Prop)]);
}

pub trait DrawIsosceles: Draw {
    fn draw_isosceles(
        &self,
        centre: Point,
        dirn: Dirn,
        base: UFDRNum,
        height: UFDRNum,
        fill: bool,
    ) {
        let half_base = FDRNum::from(base / 2u8);
        let half_height = FDRNum::from(height / 2u8);
        let points = match dirn {
            Dirn::Up => vec![
                Point {
                    x: centre.x - half_base,
                    y: centre.y - half_height,
                },
                Point {
                    x: centre.x,
                    y: centre.y + half_height,
                },
                Point {
                    x: centre.x + half_base,
                    y: centre.y - half_height,
                },
            ],
            Dirn::Down => vec![
                Point {
                    x: centre.x - half_base,
                    y: centre.y + half_height,
                },
                Point {
                    x: centre.x,
                    y: centre.y - half_height,
                },
                Point {
                    x: centre.x + half_base,
                    y: centre.y + half_height,
                },
            ],
            Dirn::Right => vec![
                Point {
                    x: centre.x - half_height,
                    y: centre.y - half_base,
                },
                Point {
                    x: centre.x - half_height,
                    y: centre.y + half_base,
                },
                Point {
                    x: centre.x + half_height,
                    y: centre.y,
                },
            ],
            Dirn::Left => vec![
                Point {
                    x: centre.x + half_height,
                    y: centre.y - half_base,
                },
                Point {
                    x: centre.x + half_height,
                    y: centre.y + half_base,
                },
                Point {
                    x: centre.x - half_height,
                    y: centre.y,
                },
            ],
        };
        self.draw_polygon(&points, fill);
    }
}

pub trait DrawShapes: DrawIsosceles {
    fn draw_circle(&self, centre: Point, radius: UFDRNum, fill: bool);

    fn draw_diamond(&self, centre: Point, side_length: UFDRNum, fill: bool) {
        let dist = FDRNum::from(side_length / 2u8);
        let points = vec![
            Point {
                x: centre.x,
                y: centre.y + dist,
            },
            Point {
                x: centre.x + dist,
                y: centre.y,
            },
            Point {
                x: centre.x,
                y: centre.y - dist,
            },
            Point {
                x: centre.x - dist,
                y: centre.y,
            },
        ];
        self.draw_polygon(&points, fill);
    }

    fn draw_square(&self, centre: Point, side_length: UFDRNum, fill: bool) {
        let half_side = FDRNum::from(side_length / 2u8);
        let points = vec![
            Point {
                x: centre.x - half_side,
                y: centre.y - half_side,
            },
            Point {
                x: centre.x - half_side,
                y: centre.y + half_side,
            },
            Point {
                x: centre.x + half_side,
                y: centre.y + half_side,
            },
            Point {
                x: centre.x + half_side,
                y: centre.y - half_side,
            },
        ];
        self.draw_polygon(&points, fill);
    }

    fn draw_equilateral(&self, centre: Point, dirn: Dirn, side_length: UFDRNum, fill: bool) {
        let half_base = FDRNum::from(side_length / 2u8);
        let half_height = FDRNum::from(side_length * UFDRNum::SQRT_3 / 4u8);
        let points = match dirn {
            Dirn::Up => vec![
                Point {
                    x: centre.x - half_base,
                    y: centre.y - half_height,
                },
                Point {
                    x: centre.x,
                    y: centre.y + half_height,
                },
                Point {
                    x: centre.x + half_base,
                    y: centre.y - half_height,
                },
            ],
            Dirn::Down => vec![
                Point {
                    x: centre.x - half_base,
                    y: centre.y + half_height,
                },
                Point {
                    x: centre.x,
                    y: centre.y - half_height,
                },
                Point {
                    x: centre.x + half_base,
                    y: centre.y + half_height,
                },
            ],
            Dirn::Right => vec![
                Point {
                    x: centre.x - half_height,
                    y: centre.y - half_base,
                },
                Point {
                    x: centre.x - half_height,
                    y: centre.y + half_base,
                },
                Point {
                    x: centre.x + half_height,
                    y: centre.y,
                },
            ],
            Dirn::Left => vec![
                Point {
                    x: centre.x + half_height,
                    y: centre.y - half_base,
                },
                Point {
                    x: centre.x + half_height,
                    y: centre.y + half_base,
                },
                Point {
                    x: centre.x - half_height,
                    y: centre.y,
                },
            ],
        };
        self.draw_polygon(&points, fill);
    }

    fn draw_plus_sign(&self, centre: Point, side_length: UFDRNum) {
        let half_side = FDRNum::from(side_length / 2u8);
        let points = vec![
            Point {
                x: centre.x,
                y: centre.y - half_side,
            },
            Point {
                x: centre.x,
                y: centre.y + half_side,
            },
        ];
        self.draw_line(&points);
        let points = vec![
            Point {
                x: centre.x - half_side,
                y: centre.y,
            },
            Point {
                x: centre.x + half_side,
                y: centre.y,
            },
        ];
        self.draw_line(&points);
    }
}

pub trait InsertImage: Canvas {
    fn insert_image(&self, at_point: Point, image: &Image);
}
