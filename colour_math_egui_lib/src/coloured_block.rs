// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cell::{Cell, RefCell};

use egui::{
    Color32, ColorImage, Painter, Pos2, Rect, Response, Sense, TextureHandle, TextureOptions, pos2,
};

use colour_math::Colour;
use colour_math::fixed_denominator_rational_numbers::{FDRNum, UFDRNum};
use colour_math_beigui::*;

use crate::{
    ColourMathFrom, ColourMathInto, FromColourMath, colour::*, screen_sampler::ShowScreenSampler,
};

impl ColourMathFrom<&Image> for ColorImage {
    fn cm_from(image: &Image) -> Self {
        match image.has_alpha {
            true => ColorImage::from_rgba_unmultiplied(image.dimensions(), &image.bytes),
            false => ColorImage::from_rgb(image.dimensions(), &image.bytes),
        }
    }
}

pub struct Block {
    pub painter: Painter,
    fill_colour: Cell<Color32>,
    line_colour: Cell<Color32>,
    textures: RefCell<Vec<TextureHandle>>,
    line_width: Cell<f32>,
}

impl Block {
    pub fn new(painter: Painter) -> Self {
        Self {
            painter,
            textures: RefCell::new(Vec::new()),
            fill_colour: Cell::new(Color32::BLACK),
            line_colour: Cell::new(Color32::BLACK),
            line_width: Cell::new(1.0),
        }
    }

    /// Transform a `Point` in the virtual canvas to a screen position.
    pub fn transform_point(&self, point: Point) -> Pos2 {
        Pos2::from_cm(point)
    }

    /// Transform a list of `Point`s in the virtual canvas to a list of screen positions.
    pub fn transform_points(&self, points: &[Point]) -> Vec<Pos2> {
        points.iter().map(|p| self.transform_point(*p)).collect()
    }
}

impl Canvas for Block {
    fn size(&self) -> Size {
        Size::cm_from(self.painter.clip_rect())
    }

    fn set_background_colour(&self, colour: &impl Colour) {
        self.painter.rect_filled(
            self.painter.clip_rect(),
            0.0,
            colour.into_rgb::<u8>().into_color32(),
        );
    }
}

impl DrawLines for Block {
    fn set_line_colour(&self, colour: &impl Colour) {
        self.line_colour.set(colour.into_rgb::<u8>().into_color32());
    }

    fn set_line_width(&self, width: UFDRNum) {
        self.line_width.set(f32::from(width));
    }

    fn draw_line(&self, line: &[Point]) {
        if line.len() > 1 {
            let points = self.transform_points(line);
            let stroke = egui::Stroke::new(self.line_width.get(), self.line_colour.get());
            self.painter.add(egui::Shape::line(points, stroke));
        }
    }
}

impl DrawPolygon for Block {
    fn set_fill_colour(&self, colour: &impl Colour) {
        self.fill_colour.set(colour.into_rgb::<u8>().into_color32());
    }

    fn draw_polygon(&self, polygon: &[Point], fill: bool) {
        if polygon.len() > 1 {
            let points = self.transform_points(polygon);
            if fill {
                self.painter.add(egui::Shape::convex_polygon(
                    points,
                    self.fill_colour.get(),
                    egui::Stroke::NONE,
                ));
            } else {
                let stroke = egui::Stroke::new(self.line_width.get(), self.line_colour.get());
                self.painter.add(egui::Shape::closed_line(points, stroke));
            }
        }
    }
}

impl InsertImage for Block {
    fn insert_image(&self, at_point: Point, image: &Image) {
        let color_image = ColorImage::cm_from(image);

        let texture = self.painter.ctx().load_texture(
            "block_inserted_image",
            color_image,
            TextureOptions::default(),
        );

        let local_centre = Pos2::from_cm(at_point).to_vec2();
        let screen_centre = self.painter.clip_rect().min + local_centre;

        let rect = Rect::from_min_size(screen_centre, texture.resolution_vec2());
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

        self.painter.image(texture.id(), rect, uv, Color32::WHITE);

        self.textures.borrow_mut().push(texture);
    }
}

pub trait ShowColouredBlock {
    fn show(&mut self, ui: &mut egui::Ui) -> Response;
}

impl ShowColouredBlock for ColouredBlock {
    fn show(&mut self, ui: &mut egui::Ui) -> Response {
        let size: egui::Vec2 = self.size.cm_into();

        let (resp, painter) = ui.allocate_painter(size, Sense::CLICK);

        self.screen_sampler.show(ui.ctx());

        let block = Block::new(painter);

        self.draw(&block);

        let click_key = resp.id.with("context_click_pos");
        if resp.secondary_clicked()
            && let Some(screen_pos) = resp.interact_pointer_pos()
        {
            let local = screen_pos - resp.rect.min;
            let pt = Point::from([FDRNum::from(local.x as f64), FDRNum::from(local.y as f64)]);
            ui.ctx().data_mut(|d| d.insert_temp(click_key, pt));
        }

        resp.context_menu(|ui| {
            let click_pos: Option<Point> = ui.ctx().data(|d| d.get_temp(click_key));

            if let Some(sample) = self.screen_sampler.clipboard.clone()
                && ui.button("📋 Paste?").clicked()
            {
                let centre = click_pos.unwrap_or_else(|| self.size.centre());
                self.insert_image_at(sample, centre);
                ui.close();
            }

            if ui.button("❌ Delete Active Sample").clicked() {
                if let Some(pt) = click_pos {
                    self.remove_image_at(&pt);
                }
                ui.close();
            }
        });

        resp
    }
}
