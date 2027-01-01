// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.
use std::cmp::Ordering;

use colour_math::fixed_denominator_rational_numbers::*;

use colour_math::{
    Colour, ColourAttributes, HueConstants, LightLevel, RGBConstants, ScalarAttributeType,
    attributes::Value, hcv::HCV, hue::*, rgb::RGB,
};

use colour_math_derive::Colour;

use crate::{DrawShapes, Point};

#[derive(Debug)]
pub struct Zoom {
    scale: UFDRNum,
}

impl Zoom {
    const DELTA: UFDRNum = UFDRNum(UFDRNum::ONE.0 * 25 / 1000);
    const MAX: UFDRNum = UFDRNum(UFDRNum::ONE.0 * 10);

    pub fn decr(&mut self) {
        self.scale = (self.scale - Self::DELTA).max(UFDRNum::ONE);
    }

    pub fn incr(&mut self) {
        self.scale = (self.scale + Self::DELTA).min(Self::MAX);
    }

    pub fn scale(&self) -> UFDRNum {
        self.scale
    }
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            scale: UFDRNum::ONE,
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Shape {
    Circle,
    Diamond,
    Square,
    BackSight,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Proximity {
    Enclosed(UFDRNum),
    NotEnclosed(UFDRNum),
}

impl PartialOrd for Proximity {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Proximity {
    fn cmp(&self, other: &Self) -> Ordering {
        match self {
            Self::Enclosed(mine) => match other {
                Self::Enclosed(other) => mine.cmp(other),
                Self::NotEnclosed(_) => Ordering::Less,
            },
            Self::NotEnclosed(mine) => match other {
                Self::Enclosed(_) => Ordering::Greater,
                Self::NotEnclosed(other) => mine.cmp(other),
            },
        }
    }
}

pub trait ShapeConsts {
    const SIN_45: Self;
    const SHAPE_SIDE: Self;
    const SHAPE_HALF_SIDE: Self;
    const SHAPE_RADIUS: Self;
}

impl ShapeConsts for UFDRNum {
    const SIN_45: Self = Self(Self::SQRT_2.0 / 2);
    const SHAPE_SIDE: Self = Self(Self::ONE.0 * 6 / 100);
    const SHAPE_HALF_SIDE: Self = Self(Self::SHAPE_SIDE.0 / 2);
    const SHAPE_RADIUS: Self = Self::SHAPE_HALF_SIDE;
}

impl ShapeConsts for FDRNum {
    const SIN_45: Self = Self(Self::SQRT_2.0 / 2);
    const SHAPE_SIDE: Self = Self(Self::ONE.0 * 6 / 100);
    const SHAPE_HALF_SIDE: Self = Self(Self::SHAPE_SIDE.0 / 2);
    const SHAPE_RADIUS: Self = Self::SHAPE_HALF_SIDE;
}

#[derive(Debug, Clone, Copy)]
enum CachedPoint {
    Hued(Point),
    Grey(Point),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ColouredShapeKey {
    pub id: String,
    pub shape: Shape,
}

#[derive(Debug, Colour)]
pub struct ColouredShape {
    key: ColouredShapeKey,
    #[colour]
    colour: RGB<u8>,
    cached_point: CachedPoint,
    tooltip_text: String,
}

impl ColouredShape {
    pub fn new(key: ColouredShapeKey, colour: &impl Colour, tooltip_text: &str) -> Self {
        let cached_point = if let Some(hue_angle) = colour.hue_angle() {
            CachedPoint::Hued(Point::from((hue_angle, UFDRNum::ONE)))
        } else {
            CachedPoint::Grey(Point {
                x: FDRNum::from(-1.05),
                y: FDRNum::ONE - FDRNum::from_prop(colour.value().into_prop()) * 2,
            })
        };

        Self {
            key,
            colour: colour.into_rgb(),
            cached_point,
            tooltip_text: tooltip_text.to_string(),
        }
    }

    pub fn key(&self) -> &ColouredShapeKey {
        &self.key
    }

    pub fn id(&self) -> &str {
        &self.key.id
    }

    pub fn shape(&self) -> &Shape {
        &self.key.shape
    }

    fn xy(&self, scalar_attribute: ScalarAttributeType, zoom: &Zoom) -> Point {
        match self.cached_point {
            CachedPoint::Hued(point) => {
                point
                    * UFDRNum::from_prop(self.colour.scalar_attribute_prop(scalar_attribute))
                    * zoom.scale()
            }
            CachedPoint::Grey(point) => point * zoom.scale(),
        }
    }

    pub fn draw_shape(
        &self,
        scalar_attribute: ScalarAttributeType,
        zoom: &Zoom,
        draw_shapes: &impl DrawShapes,
    ) {
        draw_shapes.set_fill_colour(&self.colour);
        draw_shapes.set_line_colour(&self.colour.best_foreground());
        draw_shapes.set_line_width(UFDRNum::from(0.01));
        let xy = self.xy(scalar_attribute, zoom);
        match self.key.shape {
            Shape::Circle => {
                draw_shapes.draw_circle(xy, UFDRNum::SHAPE_RADIUS, true);
                draw_shapes.draw_circle(xy, UFDRNum::SHAPE_RADIUS, false);
            }
            Shape::Diamond => {
                draw_shapes.draw_diamond(xy, UFDRNum::SHAPE_SIDE, true);
                draw_shapes.draw_diamond(xy, UFDRNum::SHAPE_SIDE, false);
            }
            Shape::Square => {
                draw_shapes.draw_square(xy, UFDRNum::SHAPE_SIDE, true);
                draw_shapes.draw_square(xy, UFDRNum::SHAPE_SIDE, false);
            }
            Shape::BackSight => {
                draw_shapes.draw_circle(xy, UFDRNum::SHAPE_RADIUS, true);
                draw_shapes.draw_circle(xy, UFDRNum::SHAPE_RADIUS, false);
                draw_shapes.draw_plus_sign(xy, UFDRNum::SHAPE_SIDE);
            }
        }
    }

    fn proximity_to(
        &self,
        point: Point,
        scalar_attribute: ScalarAttributeType,
        zoom: &Zoom,
    ) -> Proximity {
        let delta = self.xy(scalar_attribute, zoom) - point;
        let distance = delta.hypot();
        match self.key.shape {
            Shape::Circle | Shape::BackSight => {
                if distance < UFDRNum::SHAPE_RADIUS {
                    Proximity::Enclosed(distance)
                } else {
                    Proximity::NotEnclosed(distance)
                }
            }
            Shape::Square => {
                let x = delta.x.abs();
                let y = delta.y.abs();
                if x < FDRNum::SHAPE_HALF_SIDE && y < FDRNum::SHAPE_HALF_SIDE {
                    Proximity::Enclosed(distance)
                } else {
                    Proximity::NotEnclosed(distance)
                }
            }
            Shape::Diamond => {
                // Rotate 45 degrees
                let x = ((delta.x - delta.y) * FDRNum::SIN_45).abs();
                let y = ((delta.x + delta.y) * FDRNum::SIN_45).abs();
                if x < FDRNum::SHAPE_HALF_SIDE && y < FDRNum::SHAPE_HALF_SIDE {
                    Proximity::Enclosed(distance)
                } else {
                    Proximity::NotEnclosed(distance)
                }
            }
        }
    }
}

pub trait MakeColouredShape {
    const SHAPE: Shape;
    fn coloured_shape_key(&self) -> ColouredShapeKey;
    fn coloured_shape(&self) -> ColouredShape;
}

impl<L: LightLevel> MakeColouredShape for RGB<L> {
    const SHAPE: Shape = Shape::Circle;

    fn coloured_shape_key(&self) -> ColouredShapeKey {
        let id = format!("ID: {}", self.pango_string());
        ColouredShapeKey {
            id,
            shape: Self::SHAPE,
        }
    }

    fn coloured_shape(&self) -> ColouredShape {
        let key = self.coloured_shape_key();
        let tooltip_text = format!("RGB: {}", key.id);
        ColouredShape::new(key, self, &tooltip_text)
    }
}

impl<L: LightLevel> From<RGB<L>> for ColouredShape {
    fn from(rgb: RGB<L>) -> Self {
        rgb.coloured_shape()
    }
}

impl<L: LightLevel> From<(RGB<L>, Shape)> for ColouredShape {
    fn from((rgb, shape): (RGB<L>, Shape)) -> Self {
        let pango_string = rgb.pango_string();
        let id = format!("ID: {}", pango_string);
        let key = ColouredShapeKey { id, shape };
        let tooltip_text = format!("RGB: {}", pango_string);
        Self::new(key, &rgb, &tooltip_text)
    }
}

pub trait Graticule {
    fn draw_rings(num_rings: u8, zoom: &Zoom, draw_shapes: &impl DrawShapes) {
        draw_shapes.set_line_width(UFDRNum::from(0.01));
        draw_shapes.set_line_colour(&HCV::WHITE); // * UFDRNumber::from(0.25));
        let centre = Point::default();
        for num in 1..=num_rings {
            let radius: UFDRNum = UFDRNum::ONE * num as u32 / num_rings as u32;
            draw_shapes.draw_circle(centre, radius * zoom.scale(), false);
        }
    }

    fn draw_spokes(start_ring: UFDRNum, zoom: &Zoom, draw_shapes: &impl DrawShapes) {
        draw_shapes.set_line_width(UFDRNum::from(0.015));
        for hue in Hue::PRIMARIES
            .iter()
            .chain(Hue::SECONDARIES.iter())
            .chain(Hue::IN_BETWEENS.iter())
        {
            draw_shapes.set_line_colour(&hue.max_chroma_hcv());
            let angle = hue.angle();
            let start: Point = (angle, start_ring).into();
            let end: Point = (angle, UFDRNum::ONE).into();
            draw_shapes.draw_line(&[start * zoom.scale(), end * zoom.scale()]);
        }
    }

    fn draw_graticule(&self, zoom: &Zoom, draw_shapes: &impl DrawShapes) {
        draw_shapes.set_background_colour(&HCV::new_grey(Value::ONE / 2));
        Self::draw_spokes(UFDRNum::from(0.1), zoom, draw_shapes);
        Self::draw_rings(10, zoom, draw_shapes);
    }
}

#[derive(Debug)]
pub struct HueWheel {
    shapes: Vec<ColouredShape>,
    target: Option<ColouredShape>,
    zoom: Zoom,
    pub scalar_attributes: Vec<ScalarAttributeType>,
    pub scalar_attribute: ScalarAttributeType,
    pub pan_offset: Point,
    pub side_dimension: UFDRNum,
}

impl Default for HueWheel {
    fn default() -> Self {
        HueWheel::builder().build()
    }
}

impl Graticule for HueWheel {}

impl HueWheel {
    pub fn builder() -> HueWheelBuilder {
        HueWheelBuilder::default()
    }

    pub fn decr_zoom(&mut self) {
        self.zoom.decr();
    }

    pub fn incr_zoom(&mut self) {
        self.zoom.incr();
    }

    pub fn set_scalar_attribute(&mut self, scalar_attribute: ScalarAttributeType) {
        self.scalar_attribute = scalar_attribute
    }

    pub fn set_pan_offset(&mut self, pan_offset: Point) {
        self.pan_offset = pan_offset
    }

    pub fn set_side_dimension(&mut self, side_dimension: UFDRNum) {
        self.side_dimension = side_dimension
    }

    pub fn move_pan_offset(&mut self, delta: Point) {
        self.pan_offset += delta
    }

    pub fn recentre(&mut self) {
        self.pan_offset = Point::default()
    }

    pub fn draw(&self, draw_shapes: &impl DrawShapes) {
        self.draw_graticule(&self.zoom, draw_shapes);
        for shape in self.shapes.iter() {
            shape.draw_shape(self.scalar_attribute, &self.zoom, draw_shapes);
        }
        if let Some(ref target) = self.target {
            target.draw_shape(self.scalar_attribute, &self.zoom, draw_shapes)
        }
    }

    fn nearest_to(&self, point: Point) -> Option<(&ColouredShape, Proximity)> {
        let mut nearest: Option<(&ColouredShape, Proximity)> = None;
        for shape in self.shapes.iter() {
            let proximity = shape.proximity_to(point, self.scalar_attribute, &self.zoom);
            if let Some((_, nearest_so_far)) = nearest {
                if proximity < nearest_so_far {
                    nearest = Some((shape, proximity));
                }
            } else {
                nearest = Some((shape, proximity));
            }
        }
        nearest
    }

    pub fn item_at_point(&self, point: Point) -> Option<&ColouredShape> {
        if let Some((shape, Proximity::Enclosed(_))) = self.nearest_to(point) {
            Some(shape)
        } else {
            None
        }
    }

    pub fn tooltip_for_point(&self, point: Point) -> Option<String> {
        if let Some(shape) = self.item_at_point(point) {
            return Some(shape.tooltip_text.to_string());
        }
        None
    }

    pub fn add_item(&mut self, coloured_item: ColouredShape) -> Option<ColouredShape> {
        let key = coloured_item.key();
        match self.shapes.binary_search_by_key(&key, |s| s.key()) {
            Ok(index) => {
                self.shapes.push(coloured_item);
                let old = self.shapes.swap_remove(index);
                Some(old)
            }
            Err(index) => {
                self.shapes.insert(index, coloured_item);
                None
            }
        }
    }

    pub fn remove_item(&mut self, key: &ColouredShapeKey) -> Option<ColouredShape> {
        match self.shapes.binary_search_by_key(&key, |s| s.key()) {
            Ok(index) => Some(self.shapes.remove(index)),
            Err(_) => None,
        }
    }

    pub fn remove_all(&mut self) {
        self.shapes.clear();
    }

    pub fn set_target_colour(&mut self, colour: Option<&impl Colour>) {
        if let Some(colour) = colour {
            let id = "###target###".to_string();
            let key = ColouredShapeKey {
                id,
                shape: Shape::BackSight,
            };
            let tooltip_text = format!("Target Colour ({})", colour.pango_string());
            self.target = Some(ColouredShape::new(key, colour, &tooltip_text));
        } else {
            self.target = None;
        }
    }
}

#[derive(Debug)]
pub struct HueWheelBuilder {
    side_dimension: UFDRNum,
    scalar_attributes: Option<Vec<ScalarAttributeType>>,
    default_scalar_attribute: Option<ScalarAttributeType>,
}

impl Default for HueWheelBuilder {
    fn default() -> Self {
        Self {
            side_dimension: 640u64.into(),
            scalar_attributes: None,
            default_scalar_attribute: None,
        }
    }
}

impl HueWheelBuilder {
    pub fn side_dimension(&mut self, side_dimension: UFDRNum) -> &mut Self {
        self.side_dimension = side_dimension;
        self
    }

    pub fn scalar_attributes(&mut self, scalar_attributes: &[ScalarAttributeType]) -> &mut Self {
        self.scalar_attributes = Some(scalar_attributes.to_vec());
        self
    }

    pub fn default_scalar_attribute(
        &mut self,
        default_scalar_attribute: ScalarAttributeType,
    ) -> &mut Self {
        self.default_scalar_attribute = Some(default_scalar_attribute);
        self
    }

    pub fn build(&self) -> HueWheel {
        let scalar_attributes = self.scalar_attributes.clone().unwrap_or(vec![
            ScalarAttributeType::Value,
            ScalarAttributeType::Chroma,
        ]);

        let scalar_attribute = self.default_scalar_attribute.unwrap_or(
            *scalar_attributes
                .first()
                .unwrap_or(&ScalarAttributeType::Value),
        );

        HueWheel {
            scalar_attributes,
            scalar_attribute,
            shapes: vec![],
            zoom: Zoom::default(),
            target: None,
            pan_offset: Point::default(),
            side_dimension: self.side_dimension,
        }
    }
}
