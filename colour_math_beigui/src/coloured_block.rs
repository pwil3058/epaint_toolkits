// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{
    Colour, ColourAttributes, RGB, RGBConstants,
    fixed_denominator_rational_numbers::{FDRNum, UFDRNum},
};

use crate::{DrawLines, DrawPolygon, Image, InsertImage, Point, ScreenSampler, Size};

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
        (point.x - self.centre.x).abs() <= (self.size.width / 2u8).into()
            && (point.y - self.centre.y).abs() <= (self.size.height / 2u8).into()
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

#[derive(Clone, Copy, Debug, Default)]
pub struct AverageRGB {
    sums: [u128; 3],
    count: u128,
}

impl AverageRGB {
    #[inline]
    pub fn add_chunk(&mut self, chunk: &[u8; 3]) {
        for (sum, u) in self.sums.iter_mut().zip(chunk) {
            *sum += *u as u128
        }
        self.count += 1;
    }

    pub fn add_image(&mut self, image: &Image) {
        if image.has_alpha {
            let (chunks, _) = image.bytes.as_chunks::<4>();
            for chunk in chunks {
                self.add_chunk(chunk[0..3].try_into().unwrap())
            }
        } else {
            let (chunks, _) = image.bytes.as_chunks::<3>();
            for chunk in chunks {
                self.add_chunk(chunk)
            }
        }
    }

    pub fn average(&self) -> Option<RGB<u8>> {
        if self.count > 0 {
            let avg: [u8; 3] = self
                .sums
                .iter()
                .map(|s| (s / self.count).try_into().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            Some(RGB::<u8>::from(avg))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct ColouredBlock {
    pub colour: RGB<u8>,
    pub size: Size,
    pub target_colour: Option<RGB<u8>>,
    pub screen_sampler: ScreenSampler,
    pub sample_images: Vec<SampleImage>,
    pub auto_match_on_insert: bool,
}

impl Default for ColouredBlock {
    fn default() -> Self {
        ColouredBlockBuilder::default().build()
    }
}

impl ColouredBlock {
    pub fn builder() -> ColouredBlockBuilder {
        ColouredBlockBuilder::default()
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        self.colour = colour.into_rgb::<u8>()
    }

    pub fn set_target_colour(&mut self, colour: Option<&impl Colour>) {
        self.target_colour = if let Some(colour) = colour {
            Some(colour.into_rgb::<u8>())
        } else {
            None
        }
    }

    pub fn set_width(&mut self, width: UFDRNum) {
        self.size.width = width
    }

    pub fn has_samples(&self) -> bool {
        !self.sample_images.is_empty()
    }

    pub fn width(&self) -> UFDRNum {
        self.size.width
    }

    pub fn draw(&self, canvas: &(impl InsertImage + DrawPolygon + DrawLines)) {
        canvas.set_background_colour(&self.colour);
        if let Some(target_colour) = self.target_colour {
            let cx = FDRNum::from(self.size.width / 2u8);
            let cy = FDRNum::from(self.size.height / 2u8);
            let side = self.size.width.min(self.size.height);
            let arm = FDRNum::from(side / 4u8);
            let thick = FDRNum::from(side / 12u8);

            let v_bar = [
                Point::new(cx - thick, cy - arm),
                Point::new(cx + thick, cy - arm),
                Point::new(cx + thick, cy + arm),
                Point::new(cx - thick, cy + arm),
            ];
            let h_bar = [
                Point::new(cx - arm, cy - thick),
                Point::new(cx + arm, cy - thick),
                Point::new(cx + arm, cy + thick),
                Point::new(cx - arm, cy + thick),
            ];
            let cross = [
                Point::new(cx - thick, cy - arm),
                Point::new(cx + thick, cy - arm),
                Point::new(cx + thick, cy - thick),
                Point::new(cx + arm, cy - thick),
                Point::new(cx + arm, cy + thick),
                Point::new(cx + thick, cy + thick),
                Point::new(cx + thick, cy + arm),
                Point::new(cx - thick, cy + arm),
                Point::new(cx - thick, cy + thick),
                Point::new(cx - arm, cy + thick),
                Point::new(cx - arm, cy - thick),
                Point::new(cx - thick, cy - thick),
            ];

            canvas.set_fill_colour(&target_colour);
            canvas.draw_polygon(&v_bar, true);
            canvas.draw_polygon(&h_bar, true);
            canvas.set_line_colour(&target_colour.best_foreground());
            canvas.set_line_width(1.0.into());
            canvas.draw_polygon(&cross, false);
        } else {
            for sample_image in self.sample_images.iter() {
                canvas.insert_image(sample_image.rectangle.centre, &sample_image.image)
            }
        }
    }

    pub fn insert_image_at(&mut self, image: Image, centre: Point) {
        let sample_image = SampleImage::from((image, centre));
        self.sample_images.push(sample_image);
        if self.auto_match_on_insert {
            self.auto_match_sample_rgb_average()
        }
    }

    pub fn auto_match_sample_rgb_average(&mut self) {
        if let Some(rgb) = self.average_sample_rgb() {
            self.set_colour(&rgb)
        }
    }

    pub fn set_target_colour_from_samples(&mut self) {
        self.set_target_colour(self.average_sample_rgb().as_ref())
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

    pub fn average_sample_rgb(&self) -> Option<RGB<u8>> {
        let mut averager = AverageRGB::default();
        for sample_image in self.sample_images.iter() {
            averager.add_image(&sample_image.image)
        }
        averager.average()
    }
}

#[derive(Debug, Default)]
pub struct ColouredBlockBuilder {
    size: Option<(UFDRNum, UFDRNum)>,
    initial_colour: Option<RGB<u8>>,
}

impl ColouredBlockBuilder {
    pub fn size(&mut self, width: UFDRNum, height: UFDRNum) -> &mut Self {
        self.size = Some((width, height));
        self
    }

    pub fn initial_colour(&mut self, colour: &impl Colour) -> &mut Self {
        self.initial_colour = Some(colour.into_rgb());
        self
    }

    pub fn build(&self) -> ColouredBlock {
        let size = if let Some((width, height)) = self.size {
            Size { width, height }
        } else {
            Size {
                width: 220u8.into(),
                height: 220u8.into(),
            }
        };

        let colour = if let Some(colour) = self.initial_colour {
            colour
        } else {
            RGB::<u8>::MEDIUM_GREY
        };

        ColouredBlock {
            colour,
            size,
            target_colour: None,
            screen_sampler: ScreenSampler::default(),
            sample_images: vec![],
            auto_match_on_insert: false,
        }
    }
}
