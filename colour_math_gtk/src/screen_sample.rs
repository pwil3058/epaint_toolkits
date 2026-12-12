// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cell::{Cell, RefCell};
use std::error;
use std::fmt;
use std::io;
use std::rc::Rc;

use colour_math_beigui::{Image, Point, ScreenSampler};

use crate::cairo;
use crate::gdk::{self, SeatCapabilities};
use crate::glib;
use crate::gtk;
use crate::gtk::prelude::*;

#[derive(Debug, Clone)]
pub enum FailureReason {
    GrabFailed(gdk::GrabStatus),
    SeatNotFound,
    UserCancelled,
    NoDefaultScreen,
    NonCompositing,
    NoRGBAVisual,
    CaptureError(String),
    IOError(io::ErrorKind, String),
}

#[derive(Debug, Clone)]
pub struct Failure {
    reason: FailureReason,
    message: String,
}

impl Failure {
    pub fn new(reason: FailureReason) -> Self {
        let message = match &reason {
            FailureReason::GrabFailed(status) => format!("Grab failed: {status}"),
            FailureReason::SeatNotFound => "Seat not found".to_string(),
            FailureReason::UserCancelled => "User cancelled".to_string(),
            FailureReason::NoDefaultScreen => "No default screen".to_string(),
            FailureReason::NonCompositing => "Non compositing screen".to_string(),
            FailureReason::NoRGBAVisual => "No RGBA visual".to_string(),
            FailureReason::CaptureError(err) => format!("Screen capture failed: {err}"),
            FailureReason::IOError(_, desc) => format!("I/O Error: {desc}"),
        };
        Self { reason, message }
    }

    pub fn user_cancelled(&self) -> bool {
        matches!(self.reason, FailureReason::UserCancelled)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl error::Error for Failure {}

impl From<io::Error> for Failure {
    fn from(err: io::Error) -> Self {
        Self::new(FailureReason::IOError(err.kind(), err.to_string()))
    }
}

pub fn screen_sampling_available() -> bool {
    SelectAreaOverlay::is_available() && PointerAndKeyboard::is_available()
}

/// Opens the transparent GTK3 selection overlay, captures the selected screen region
/// via `ScreenSampler` (`xcap`), stores it in `sampler.clipboard`, and returns the `Image`.
pub fn take_screen_sample(sampler: Rc<RefCell<ScreenSampler>>) -> Result<Image, Failure> {
    let overlay = SelectAreaOverlay::create(Rc::clone(&sampler))?;
    let grab = PointerAndKeyboard::grab(&overlay.window)?;

    gtk::main();

    grab.ungrab();
    let scale_factor = overlay.window.scale_factor() as f64;
    unsafe { overlay.window.destroy() };

    sampler
        .borrow_mut()
        .finish_and_capture(scale_factor)
        .map_err(|e| Failure::new(FailureReason::CaptureError(e)))?
        .ok_or_else(|| Failure::new(FailureReason::UserCancelled))
}

struct SelectAreaOverlay {
    window: gtk::Window,
}

impl SelectAreaOverlay {
    fn is_available() -> bool {
        gdk::Screen::default()
            .map(|s| s.is_composited() && s.rgba_visual().is_some())
            .unwrap_or(false)
    }

    fn create(sampler: Rc<RefCell<ScreenSampler>>) -> Result<Rc<Self>, Failure> {
        let screen =
            gdk::Screen::default().ok_or_else(|| Failure::new(FailureReason::NoDefaultScreen))?;

        if !screen.is_composited() {
            return Err(Failure::new(FailureReason::NonCompositing));
        }

        let visual = screen
            .rgba_visual()
            .ok_or_else(|| Failure::new(FailureReason::NoRGBAVisual))?;

        let window = gtk::Window::new(gtk::WindowType::Popup);
        window.set_visual(Some(&visual));
        window.set_app_paintable(true);
        window.add_events(
            gdk::EventMask::KEY_PRESS_MASK
                | gdk::EventMask::BUTTON_PRESS_MASK
                | gdk::EventMask::BUTTON_RELEASE_MASK
                | gdk::EventMask::BUTTON_MOTION_MASK,
        );

        sampler.borrow_mut().start_selection();
        let active_button: Rc<Cell<Option<u32>>> = Rc::new(Cell::new(None));

        // 1. Draw the dashed XOR border OUTSIDE the selected area
        let sampler_c = Rc::clone(&sampler);
        window.connect_draw(move |_, cr| {
            let s = sampler_c.borrow();
            if let (Some(p0), Some(p1)) = (s.drag_start, s.drag_current) {
                let lw = 2.0;
                let (x0, y0) = (f64::from(p0.x), f64::from(p0.y));
                let (x1, y1) = (f64::from(p1.x), f64::from(p1.y));

                cr.set_line_width(lw);
                cr.rectangle(
                    x0.min(x1) - lw,
                    y0.min(y1) - lw,
                    (x0 - x1).abs() + 2.0 * lw,
                    (y0 - y1).abs() + 2.0 * lw,
                );
                cr.set_source_rgb(0.0, 0.0, 0.0);
                cr.set_dash(&[3.0], 0.0);
                cr.set_operator(cairo::Operator::Xor);
                let _ = cr.stroke();
            }
            glib::Propagation::Proceed
        });

        // 2. Escape cancels selection
        let sampler_c = Rc::clone(&sampler);
        let btn_c = Rc::clone(&active_button);
        window.connect_key_press_event(move |_, event| {
            if event.keyval() == gdk::keys::constants::Escape {
                sampler_c.borrow_mut().cancel();
                btn_c.set(None);
                gtk::main_quit();
            }
            glib::Propagation::Stop
        });

        // 3. Mouse button down starts drag
        let sampler_c = Rc::clone(&sampler);
        let btn_c = Rc::clone(&active_button);
        window.connect_button_press_event(move |_, event| {
            if btn_c.get().is_none() {
                btn_c.set(Some(event.button()));
                let (x, y) = event.position();
                sampler_c.borrow_mut().update_drag(Point::from((x, y)));
            }
            glib::Propagation::Stop
        });

        // 4. Mouse motion updates drag
        let sampler_c = Rc::clone(&sampler);
        let btn_c = Rc::clone(&active_button);
        window.connect_motion_notify_event(move |win, event| {
            if btn_c.get().is_some() {
                let (x, y) = event.position();
                sampler_c.borrow_mut().update_drag(Point::from((x, y)));
                win.queue_draw();
            }
            glib::Propagation::Stop
        });

        // 5. Mouse button release finishes drag and exits nested `gtk::main()`
        let sampler_c = Rc::clone(&sampler);
        let btn_c = Rc::clone(&active_button);
        window.connect_button_release_event(move |win, event| {
            if btn_c.get() == Some(event.button()) {
                let (x, y) = event.position();
                sampler_c.borrow_mut().update_drag(Point::from((x, y)));
                btn_c.set(None);
                win.queue_draw();
                gtk::main_quit();
            }
            glib::Propagation::Stop
        });

        let root_window = gdk::Window::default_root_window();
        window.move_(0, 0);
        window.resize(root_window.width(), root_window.height());
        window.show();

        Ok(Rc::new(Self { window }))
    }
}

struct PointerAndKeyboard(gdk::Seat);

impl PointerAndKeyboard {
    fn is_available() -> bool {
        gdk::Display::default()
            .and_then(|d| d.default_seat())
            .map(|s| s.pointer().is_some() && s.keyboard().is_some())
            .unwrap_or(false)
    }

    fn grab<W: WidgetExt>(widget: &W) -> Result<Self, Failure> {
        let display =
            gdk::Display::default().ok_or_else(|| Failure::new(FailureReason::NoDefaultScreen))?;
        let seat = display
            .default_seat()
            .ok_or_else(|| Failure::new(FailureReason::SeatNotFound))?;
        let window = widget.window().expect("window not realized!");
        let status = seat.grab(&window, SeatCapabilities::ALL, false, None, None, None);

        if status == gdk::GrabStatus::Success {
            Ok(Self(seat))
        } else {
            Err(Failure::new(FailureReason::GrabFailed(status)))
        }
    }

    fn ungrab(&self) {
        self.0.ungrab();
    }
}
