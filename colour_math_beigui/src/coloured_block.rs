// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{Colour, RGB, fixed_denominator_rational_numbers::UFDRNum};

use crate::{Image, InsertImage, Point, Size};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Rectangle {
    pub centre: Point,
    pub size: Size,
}

impl Rectangle {
    pub fn new(centre: Point, size: Size) -> Self {
        Self { centre, size }
    }

    pub fn contains_point(&self, point: &Point) -> bool {
        (point.x - self.centre.x).abs() <= self.size.width.into()
            && (point.y - self.centre.y).abs() <= self.size.height.into()
    }
}

#[derive(Debug, Clone)]
pub struct SampleImage {
    pub image: Image,
    pub rectangle: Rectangle,
}

impl From<(Image, Point)> for SampleImage {
    fn from((image, centre): (Image, Point)) -> Self {
        let size = Size {
            width: UFDRNum(image.width as u128),
            height: UFDRNum(image.height() as u128),
        };

        let rectangle = Rectangle { centre, size };

        Self { image, rectangle }
    }
}

#[derive(Debug, Default, Clone)]
pub struct ColouredBlock {
    pub size: Size,
    pub colour: RGB<u8>,
    pub sample_images: Vec<SampleImage>,
}

impl ColouredBlock {
    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        self.colour = colour.into_rgb::<u8>()
    }

    pub fn draw(&self, canvas: &impl InsertImage) {
        canvas.set_background_colour(&self.colour);
        for sample_image in self.sample_images.iter() {
            canvas.insert_image(sample_image.rectangle.centre, &sample_image.image)
        }
    }

    pub fn insert_image_at(&mut self, image: Image, centre: Point) {
        let sample_image = SampleImage::from((image, centre));
        self.sample_images.push(sample_image);
    }

    pub fn remove_image_at(&mut self, point: &Point) -> Option<SampleImage> {
        let mut index: Option<usize> = None;
        for (i, image) in self.sample_images.iter().enumerate().rev() {
            if image.rectangle.contains_point(point) {
                index = Some(i);
                break;
            }
        }
        if let Some(index) = index {
            Some(self.sample_images.remove(index))
        } else {
            None
        }
    }
}
