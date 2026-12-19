// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::{Image, Point};

type CaptureSlot = Arc<Mutex<Option<Result<Option<Image>, String>>>>;

#[derive(Debug, Default, Clone)]
pub struct ScreenSampler {
    pub is_selecting: bool,
    pub drag_start: Option<Point>,
    pub drag_current: Option<Point>,
    pub pending_capture: Option<(Point, Point, f64)>,
    pub pending_result: Option<CaptureSlot>,
    pub clipboard: Option<Image>,
}

impl ScreenSampler {
    pub fn start_selection(&mut self) {
        self.is_selecting = true;
        self.drag_start = None;
        self.drag_current = None;
        self.pending_capture = None;
        self.pending_result = None;
    }

    pub fn update_drag(&mut self, point: Point) {
        if self.drag_start.is_none() {
            self.drag_start = Some(point);
        }
        self.drag_current = Some(point);
    }

    pub fn cancel(&mut self) {
        self.is_selecting = false;
        self.drag_start = None;
        self.drag_current = None;
        self.pending_capture = None;
        self.pending_result = None;
    }

    /// Closes the overlay immediately and queues the capture for `iced` (handled after `WindowClosed`)
    pub fn finish_selection(&mut self, scale_factor: f64) {
        self.is_selecting = false;
        if let (Some(p0), Some(p1)) = (self.drag_start.take(), self.drag_current.take()) {
            self.pending_capture = Some((p0, p1, scale_factor));
        }
    }

    /// Closes the overlay immediately and runs `xcap` on a background thread so `egui` never blocks
    pub fn finish_selection_async(&mut self, scale_factor: f64) {
        self.is_selecting = false;
        let (Some(p0), Some(p1)) = (self.drag_start.take(), self.drag_current.take()) else {
            return;
        };

        let slot: CaptureSlot = Arc::new(Mutex::new(None));
        self.pending_result = Some(Arc::clone(&slot));

        thread::spawn(move || {
            // Brief pause so the compositor unmaps the overlay viewport before xcap grabs the frame
            thread::sleep(Duration::from_millis(25));
            let res = Self::capture_between_points(p0, p1, scale_factor);
            if let Ok(mut guard) = slot.lock() {
                *guard = Some(res);
            }
        });
    }

    /// Non-blocking poll for background `xcap` completion
    pub fn poll_capture(&mut self) -> Result<Option<Image>, String> {
        // Fallback if synchronous pending_capture was queued
        if let Some((p0, p1, scale_factor)) = self.pending_capture.take() {
            let Some(image) = Self::capture_between_points(p0, p1, scale_factor)? else {
                return Ok(None);
            };
            self.clipboard = Some(image.clone());
            return Ok(Some(image));
        }

        let Some(slot) = &self.pending_result else {
            return Ok(None);
        };

        let finished = match slot.try_lock() {
            Ok(mut guard) => guard.take(),
            Err(_) => None,
        };

        let Some(result) = finished else {
            return Ok(None);
        };

        self.pending_result = None;
        let Some(image) = result? else {
            return Ok(None);
        };

        self.clipboard = Some(image.clone());
        Ok(Some(image))
    }

    /// Computes normalized physical pixel bounds from `drag_start` and `drag_current`,
    /// captures that region via `xcap`, stores it in `self.clipboard`, and returns a clone.
    pub fn finish_and_capture(&mut self, scale_factor: f64) -> Result<Option<Image>, String> {
        self.is_selecting = false;

        let (Some(p0), Some(p1)) = (self.drag_start.take(), self.drag_current.take()) else {
            return Ok(None);
        };

        let Some(image) = Self::capture_between_points(p0, p1, scale_factor)? else {
            return Ok(None);
        };

        self.clipboard = Some(image.clone());
        Ok(Some(image))
    }

    pub fn capture_between_points(
        p0: Point,
        p1: Point,
        scale_factor: f64,
    ) -> Result<Option<Image>, String> {
        let x0_log = f64::from(p0.x).min(f64::from(p1.x));
        let y0_log = f64::from(p0.y).min(f64::from(p1.y));
        let x1_log = f64::from(p0.x).max(f64::from(p1.x));
        let y1_log = f64::from(p0.y).max(f64::from(p1.y));

        let x0 = (x0_log * scale_factor).round().max(0.0) as u32;
        let y0 = (y0_log * scale_factor).round().max(0.0) as u32;
        let x1 = (x1_log * scale_factor).round().max(0.0) as u32;
        let y1 = (y1_log * scale_factor).round().max(0.0) as u32;

        let width = x1.saturating_sub(x0);
        let height = y1.saturating_sub(y0);

        if width == 0 || height == 0 {
            return Ok(None);
        }

        let monitors = xcap::Monitor::all().map_err(|e| e.to_string())?;
        let monitor = monitors
            .into_iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .or_else(|| xcap::Monitor::all().ok()?.into_iter().next())
            .ok_or_else(|| "No monitor found for screen capture".to_string())?;

        let full = monitor.capture_image().map_err(|e| e.to_string())?;
        let full_w = full.width();
        let full_h = full.height();
        let raw_rgba = full.into_raw();

        let clamped_x = x0.min(full_w);
        let clamped_y = y0.min(full_h);
        let clamped_w = width.min(full_w - clamped_x);
        let clamped_h = height.min(full_h - clamped_y);

        if clamped_w == 0 || clamped_h == 0 {
            return Ok(None);
        }

        let mut cropped = Vec::with_capacity((clamped_w * clamped_h * 4) as usize);
        let stride = (full_w * 4) as usize;
        for row in clamped_y..(clamped_y + clamped_h) {
            let start = (row as usize * stride) + (clamped_x as usize * 4);
            let end = start + (clamped_w as usize * 4);
            cropped.extend_from_slice(&raw_rgba[start..end]);
        }

        Ok(Some(Image {
            width: clamped_w as usize,
            has_alpha: true,
            bytes: cropped,
        }))
    }
}
