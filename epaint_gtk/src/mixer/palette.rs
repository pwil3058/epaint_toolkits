// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::{
    cell::{Cell, RefCell},
    fs::File,
    path::{Path, PathBuf},
    rc::Rc,
};

use gtk3_ext::{
    cairo, glib,
    gtk::{self, prelude::*},
    gtkx::{
        list::{ListViewWithPopUpMenu, ListViewWithPopUpMenuBuilder},
        paned::RememberPosition,
    },
    sav_state::{
        ChangedCondnsNotifier, MaskedCondns, SAV_HOVER_OK, SAV_NEXT_CONDN, WidgetStatesControlled,
    },
    wrapper::*,
};

#[cfg(feature = "palette_samples")]
use colour_math_cairo::Point;
use gtk3_ext::sav_state::ConditionalWidgetGroupsBuilder;
#[cfg(feature = "palette_samples")]
use gtk3_ext::{
    gdk, gdk_pixbuf,
    gtkx::menu::{ManagedMenu, ManagedMenuBuilder, MenuItemSpec},
};

use colour_math::{HCV, LegacyWeightedAverageMixer, RGBConstants, ScalarAttributeType};
use colour_math_cairo::CairoSetColour;

use epaint_beigui::MakeColouredShape;

#[cfg(feature = "targeted_mixtures")]
use colour_math::{IntoRGB, LightLevel, RGB};
#[cfg(feature = "targeted_mixtures")]
use colour_math_gtk::colour_edit::{ColourEditor, ColourEditorBuilder};

use colour_math_gtk::{
    attributes::{ColourAttributeDisplayStack, ColourAttributeDisplayStackBuilder},
    colour::GdkColour,
    hue_wheel::{GtkHueWheel, GtkHueWheelBuilder},
};

use epaint::{
    legacy_mixtures::{LegacyMixingSession, LegacyMixtureBuilder},
    legacy_paint::LegacyRangePaint,
    legacy_paint_range::LegacyRangePaintFinder,
    properties::PropertyTypes,
};

use crate::{
    icons,
    list::{MixtureListViewSpec, PaintListRow},
    mixer::{
        component::{PartsSpinButtonBox, RcPartsSpinButtonBox},
        display::{MixtureDisplayDialogManager, MixtureDisplayDialogManagerBuilder},
    },
    range::{PaintRangeManager, PaintRangeManagerBuilder},
    storage::{StorageManager, StorageManagerBuilder},
    window::PersistentWindowButtonBuilder,
};

use crate::range::display::{
    DisplayPaint, PaintDisplayDialogManager, PaintDisplayDialogManagerBuilder,
};
#[cfg(feature = "targeted_mixtures")]
use crate::range::{PaintStandardsManager, PaintStandardsManagerBuilder};

pub const IMAGE_AVAILABLE: u64 = SAV_NEXT_CONDN;
pub const HAS_SAMPLES: u64 = SAV_NEXT_CONDN << 1;
pub const MASK: u64 = IMAGE_AVAILABLE | HAS_SAMPLES;

#[cfg(feature = "palette_samples")]
struct Sample {
    pixbuf: gdk_pixbuf::Pixbuf,
    position: Point,
}

#[cfg(feature = "palette_samples")]
struct Samples {
    samples: RefCell<Vec<Sample>>,
    popup_menu: ManagedMenu,
    popup_menu_posn: Cell<Point>,
}

#[cfg(feature = "palette_samples")]
impl Default for Samples {
    fn default() -> Self {
        Self {
            samples: RefCell::new(Vec::new()),
            popup_menu: ManagedMenuBuilder::new().build(),
            popup_menu_posn: Cell::new((0.0, 0.0).into()),
        }
    }
}

#[derive(PWO, Wrapper)]
pub struct MixtureEntry {
    vbox: gtk::Box,
    id_label: gtk::Label,
    name_entry: gtk::Entry,
    notes_entry: gtk::Entry,
    cads: Rc<ColourAttributeDisplayStack>,
    drawing_area: gtk::DrawingArea,
    mix_colour: RefCell<Option<HCV>>,
    #[cfg(feature = "palette_samples")]
    samples: Samples,
    #[cfg(feature = "targeted_mixtures")]
    target_colour: RefCell<Option<HCV>>,
}

impl MixtureEntry {
    pub fn new(attributes: &[ScalarAttributeType]) -> Rc<Self> {
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let id_label = gtk::Label::builder().label("MIX#001").build();
        let name_entry = gtk::Entry::builder().build();
        let notes_entry = gtk::Entry::builder().build();
        let cads = ColourAttributeDisplayStackBuilder::new()
            .scalar_attributes(attributes)
            .build();
        #[cfg(feature = "palette_samples")]
        let drawing_area = gtk::DrawingArea::builder()
            .events(gdk::EventMask::BUTTON_PRESS_MASK)
            .height_request(100)
            .build();
        #[cfg(not(feature = "palette_samples"))]
        let drawing_area = gtk::DrawingArea::builder().height_request(100).build();

        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&id_label, false, false, 0);
        vbox.pack_start(&hbox, false, false, 0);

        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&gtk::Label::new(Some("Name: ")), false, false, 0);
        hbox.pack_start(&name_entry, true, true, 0);
        vbox.pack_start(&hbox, false, false, 0);

        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&gtk::Label::new(Some("Notes: ")), false, false, 0);
        hbox.pack_start(&notes_entry, true, true, 0);
        vbox.pack_start(&hbox, false, false, 0);
        vbox.pack_start(cads.pwo(), false, false, 0);
        vbox.pack_start(&drawing_area, true, true, 0);
        vbox.show_all();

        let mixture_entry = Rc::new(Self {
            vbox,
            id_label,
            name_entry,
            notes_entry,
            cads,
            drawing_area,
            mix_colour: RefCell::new(None),
            #[cfg(feature = "palette_samples")]
            samples: Samples::default(),
            #[cfg(feature = "targeted_mixtures")]
            target_colour: RefCell::new(None),
        });

        // POPUP
        #[cfg(feature = "palette_samples")]
        {
            let menu_item_spec = MenuItemSpec::from((
                "Paste Sample",
                None,
                Some("Paste image sample from the clipboard at this position"),
            ));
            let mixture_entry_c = Rc::clone(&mixture_entry);
            mixture_entry
                .samples
                .popup_menu
                .append_item("paste", &menu_item_spec, IMAGE_AVAILABLE)
                .expect("Duplicate menu item : paste")
                .connect_activate(move |_| {
                    let cbd = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
                    if let Some(pixbuf) = cbd.wait_for_image() {
                        let sample = Sample {
                            pixbuf,
                            position: mixture_entry_c.samples.popup_menu_posn.get(),
                        };
                        mixture_entry_c.samples.samples.borrow_mut().push(sample);
                        mixture_entry_c.drawing_area.queue_draw();
                    } else {
                        mixture_entry_c.inform_user("No image data on clipboard.", None);
                    }
                });

            let menu_item_spec = MenuItemSpec::from((
                "Remove Sample(s)",
                None,
                Some("Remove all image samples from the sample area"),
            ));
            let mixture_entry_c = Rc::clone(&mixture_entry);
            mixture_entry
                .samples
                .popup_menu
                .append_item("remove", &menu_item_spec, HAS_SAMPLES)
                .expect("Duplicate menu item: remove")
                .connect_activate(move |_| {
                    mixture_entry_c.samples.samples.borrow_mut().clear();
                    mixture_entry_c.drawing_area.queue_draw();
                });

            let mixture_entry_c = Rc::clone(&mixture_entry);
            mixture_entry
                .drawing_area
                .connect_button_press_event(move |_, event| {
                    if event.event_type() == gdk::EventType::ButtonPress && event.button() == 3 {
                        let position = Point::from(event.position());
                        let n_samples = mixture_entry_c.samples.samples.borrow().len();
                        let cbd = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
                        let mut condns = if cbd.wait_is_image_available() {
                            IMAGE_AVAILABLE
                        } else {
                            0
                        };
                        if n_samples > 0 {
                            condns += HAS_SAMPLES
                        };
                        mixture_entry_c
                            .samples
                            .popup_menu
                            .update_condns(MaskedCondns { condns, mask: MASK });
                        mixture_entry_c.samples.popup_menu_posn.set(position);
                        mixture_entry_c.samples.popup_menu.popup_at_event(event);
                        return glib::Propagation::Stop;
                        // return Inhibit(true);
                    }
                    glib::Propagation::Proceed
                    // Inhibit(false)
                });
        }

        let mixture_entry_c = Rc::clone(&mixture_entry);
        mixture_entry.drawing_area.connect_draw(move |da, ctxt| {
            mixture_entry_c.draw(da, ctxt);
            glib::Propagation::Proceed
            // Inhibit(false)
        });

        mixture_entry
    }

    #[allow(unused_variables)]
    pub fn draw(&self, drawing_area: &gtk::DrawingArea, cairo_context: &cairo::Context) {
        if let Some(ref colour) = *self.mix_colour.borrow() {
            cairo_context.set_source_colour(colour);
        } else {
            cairo_context.set_source_colour(&HCV::BLACK);
        };
        cairo_context.paint().expect("failed to paint");

        #[cfg(feature = "targeted_mixtures")]
        if let Some(ref colour) = *self.target_colour.borrow() {
            cairo_context.set_source_colour(colour);
            let width = drawing_area.allocated_width() as f64;
            let height = drawing_area.allocated_height() as f64;
            cairo_context.rectangle(width / 4.0, height / 4.0, width / 2.0, height / 2.0);
            cairo_context.fill().expect("failed to fill image");
        }

        #[cfg(feature = "palette_samples")]
        for sample in self.samples.samples.borrow().iter() {
            let buffer = sample
                .pixbuf
                .save_to_bufferv("png", &[])
                .expect("pixbuf to png error");
            let mut reader = std::io::Cursor::new(buffer);
            let surface = cairo::ImageSurface::create_from_png(&mut reader).unwrap();
            cairo_context
                .set_source_surface(&surface, sample.position.x, sample.position.y)
                .expect("failed to set source surface");
            cairo_context.paint().expect("paint error");
        }
    }

    pub fn set_mix_colour(&self, colour: Option<&impl GdkColour>) {
        if let Some(colour) = colour {
            *self.mix_colour.borrow_mut() = Some(colour.into_hcv());
            self.cads.set_colour(Some(colour));
        } else {
            *self.mix_colour.borrow_mut() = None;
            self.cads.set_colour(Option::<&HCV>::None);
        }
        self.drawing_area.queue_draw()
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn set_target_colour(&self, colour: Option<&impl GdkColour>) {
        if let Some(colour) = colour {
            *self.target_colour.borrow_mut() = Some(colour.into_hcv());
            self.cads.set_target_colour(Some(colour));
        } else {
            *self.target_colour.borrow_mut() = None;
            self.cads.set_target_colour(Option::<&HCV>::None);
        }
        self.drawing_area.queue_draw()
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn target_rgb<L: LightLevel>(&self) -> Option<RGB<L>> {
        self.target_colour
            .borrow()
            .as_ref()
            .map(|colour| colour.into_rgb::<L>())
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn target_colour(&self) -> Option<HCV> {
        use colour_math::IntoHCV;
        self.target_colour
            .borrow()
            .as_ref()
            .map(|colour| colour.into_hcv())
    }

    #[cfg(feature = "palette_samples")]
    pub fn delete_samples(&self) {
        self.samples.samples.borrow_mut().clear();
    }
}

#[derive(PWO, Wrapper)]
pub struct MixtureMixer {
    vbox: gtk::Box,
    mixing_session: RefCell<LegacyMixingSession>,
    file_manager: Rc<StorageManager>,
    notes_entry: gtk::Entry,
    hue_wheel: Rc<GtkHueWheel>,
    list_view: Rc<ListViewWithPopUpMenu>,
    attributes: Vec<ScalarAttributeType>,
    mix_entry: Rc<MixtureEntry>,
    range_paint_spinner_box: Rc<PartsSpinButtonBox>,
    change_notifier: ChangedCondnsNotifier,
    paint_range_manager: Rc<PaintRangeManager>,
    #[cfg(feature = "targeted_mixtures")]
    paint_standards_manager: Rc<PaintStandardsManager>,
    next_mix_id: Cell<u64>,
    mixture_display_dialog_manager: RefCell<MixtureDisplayDialogManager<gtk::Box>>,
    paint_display_dialog_manager: RefCell<Rc<PaintDisplayDialogManager<gtk::Box>>>,
}

impl MixtureMixer {
    const SAV_HAS_COLOUR: u64 = SAV_NEXT_CONDN;
    const SAV_HAS_TARGET: u64 = SAV_NEXT_CONDN << 1;
    pub const SAV_NOT_HAS_TARGET: u64 = SAV_NEXT_CONDN << 2;
    #[allow(dead_code)]
    const HAS_TARGET_MASK: u64 = Self::SAV_HAS_TARGET + Self::SAV_NOT_HAS_TARGET;
    const SAV_HAS_NAME: u64 = SAV_NEXT_CONDN << 3;

    fn format_mix_id(&self) -> String {
        format!("MIX#{:03}", self.next_mix_id.get())
    }

    fn advance_mix_id(&self) {
        self.next_mix_id.set(self.next_mix_id.get() + 1);
    }

    fn add_range_paint(&self, range_paint: &LegacyRangePaint) {
        self.range_paint_spinner_box.add_paint(range_paint);
        self.hue_wheel.add_item(range_paint.coloured_shape());
    }

    fn remove_range_paint(&self, range_paint: &LegacyRangePaint) {
        self.range_paint_spinner_box.remove_paint(range_paint);
        self.hue_wheel
            .remove_item(&range_paint.coloured_shape_key());
    }

    fn contributions_changed(&self) {
        let mut colour_mixer = LegacyWeightedAverageMixer::new();
        for (colour, parts) in self.range_paint_spinner_box.colour_contributions() {
            colour_mixer.add(&colour, parts);
        }
        let mut condns = MaskedCondns {
            condns: 0,
            mask: Self::SAV_HAS_COLOUR,
        };
        if let Some(colour) = colour_mixer.mixed_colour() {
            self.mix_entry.set_mix_colour(Some(&colour));
            condns.condns = Self::SAV_HAS_COLOUR;
        } else {
            self.mix_entry.set_mix_colour(Option::<&HCV>::None);
        }
        self.change_notifier.notify_changed_condns(condns);
    }

    #[cfg(feature = "targeted_mixtures")]
    fn ask_start_new_targeted_mixture(&self) {
        let tpe = TargetPaintEntry::new(&self.attributes);
        let dialog = self
            .new_dialog_builder()
            .title("New Mixed Paint Target Colour")
            .destroy_with_parent(true)
            .modal(true)
            .build();
        for button in Self::CANCEL_OK_BUTTONS.iter() {
            dialog.add_button(button.0, button.1);
        }
        dialog.content_area().pack_start(tpe.pwo(), true, true, 0);
        if dialog.run() == gtk::ResponseType::Ok {
            let rgb = tpe.rgb();
            let name = tpe.name();
            let notes = tpe.notes();
            unsafe { dialog.destroy() };
            self.start_new_targeted_mixture(&name, &notes, &rgb);
        } else {
            unsafe { dialog.destroy() };
        }
    }

    fn update_session_needs_saving(&self) {
        let digest = self
            .mixing_session
            .borrow()
            .digest()
            .expect("unrecoverable");
        self.file_manager.update_session_needs_saving(&digest);
    }

    fn update_session_is_saveable(&self) {
        self.file_manager
            .update_session_is_saveable(!self.mixing_session.borrow().notes().is_empty());
    }

    fn write_to_file<Q: AsRef<Path>>(&self, path: Q) -> epaint::Result<Vec<u8>> {
        let path: &Path = path.as_ref();
        let mut file = File::create(path)?;
        let new_digest = self.mixing_session.borrow_mut().write(&mut file)?;
        Ok(new_digest)
    }

    fn read_from_file<Q: AsRef<Path>>(&self, path: Q) -> epaint::Result<Vec<u8>> {
        let path: &Path = path.as_ref();
        let mut file = File::open(path)?;
        let session = LegacyMixingSession::read(&mut file)?;
        // TODO: completely clear the mixer
        self.notes_entry.set_text(session.notes());
        for mixture in session.mixtures() {
            for (colln_paint, _) in mixture.components() {
                self.add_range_paint(colln_paint);
            }
            self.hue_wheel.add_item(mixture.coloured_shape());
            self.list_view.add_row(&mixture.row(&self.attributes));
            self.advance_mix_id();
        }
        self.mix_entry.id_label.set_label(&self.format_mix_id());
        let digest = session.digest().expect("should work");
        *self.mixing_session.borrow_mut() = session;
        Ok(digest)
    }

    // TODO: review visibility of palette mixer methods
    #[cfg(not(feature = "targeted_mixtures"))]
    pub fn start_new_mixture(&self) {
        self.mix_entry.id_label.set_label(&self.format_mix_id());
        self.mix_entry.name_entry.set_text("");
        self.mix_entry.notes_entry.set_text("");
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn start_new_targeted_mixture(
        &self,
        name: &str,
        notes: &str,
        target_colour: &impl GdkColour,
    ) {
        self.mix_entry.id_label.set_label(&self.format_mix_id());
        self.mix_entry.name_entry.set_text(name);
        self.mix_entry.notes_entry.set_text(notes);
        self.set_target_colour(Some(target_colour));
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn set_target_colour(&self, colour: Option<&impl GdkColour>) {
        self.hue_wheel.set_target_colour(colour);
        self.mix_entry.set_target_colour(colour);
        self.paint_range_manager.set_target_colour(colour);
        if colour.is_some() {
            let masked_condns = MaskedCondns {
                condns: Self::SAV_HAS_TARGET,
                mask: Self::HAS_TARGET_MASK,
            };
            self.paint_standards_manager
                .update_popup_condns(masked_condns);
            self.change_notifier.notify_changed_condns(masked_condns);
            self.file_manager.update_tool_needs_saving(true);
        } else {
            let masked_condns = MaskedCondns {
                condns: Self::SAV_NOT_HAS_TARGET,
                mask: Self::HAS_TARGET_MASK,
            };
            self.paint_standards_manager
                .update_popup_condns(masked_condns);
            self.change_notifier.notify_changed_condns(masked_condns);
            self.file_manager.update_tool_needs_saving(false);
        }
    }

    pub fn accept_current_mixture(&self) {
        let mix_id = self.format_mix_id();
        self.advance_mix_id();
        let mut mixed_paint_builder = LegacyMixtureBuilder::new(&mix_id);
        mixed_paint_builder
            .id(&mix_id)
            .name(&self.mix_entry.name_entry.text())
            .notes(&self.mix_entry.notes_entry.text())
            .paint_components(self.range_paint_spinner_box.paint_contributions());
        #[cfg(feature = "targeted_mixtures")]
        mixed_paint_builder.targeted_colour(
            &self
                .mix_entry
                .target_colour()
                .expect("should not be accepted without target"),
        );
        let mixed_paint = mixed_paint_builder.build();
        self.hue_wheel.add_item(mixed_paint.coloured_shape());
        // #[cfg(feature = "targeted_mixtures")]
        // self.hue_wheel.add_item(mixed_paint.targeted_rgb_shape());
        self.list_view.add_row(&mixed_paint.row(&self.attributes));
        self.mix_entry.id_label.set_label(&self.format_mix_id());
        self.mix_entry.name_entry.set_text("");
        self.mix_entry.notes_entry.set_text("");
        self.range_paint_spinner_box.zero_all_parts();
        // TODO: handle case of duplicate mixed paint
        self.mixing_session.borrow_mut().add_mixture(mixed_paint);
        self.update_session_needs_saving();
    }

    pub fn cancel_current_mixture(&self) {
        self.mix_entry.id_label.set_label("MIX#???");
        self.mix_entry.name_entry.set_text("");
        self.mix_entry.notes_entry.set_text("");
        self.range_paint_spinner_box.zero_all_parts();
        #[cfg(feature = "targeted_mixtures")]
        self.set_target_colour(Option::<&HCV>::None);
    }

    pub fn full_reset(&self) -> epaint::Result<Vec<u8>> {
        #[cfg(feature = "palette_samples")]
        self.mix_entry.delete_samples();
        self.notes_entry.set_text("");
        self.cancel_current_mixture();
        *self.mixing_session.borrow_mut() = LegacyMixingSession::new();
        let digest = self.mixing_session.borrow().digest().expect("should work");
        Ok(digest)
    }

    pub fn simplify_current_parts(&self) {
        let gcd = self.range_paint_spinner_box.parts_gcd();
        self.range_paint_spinner_box.div_all_parts_by(gcd);
    }

    pub fn zero_all_parts(&self) {
        self.range_paint_spinner_box.zero_all_parts();
    }

    pub fn needs_saving(&self) -> bool {
        self.file_manager.needs_saving()
    }
}

#[derive(Default)]
pub struct PixtureMixerBuilder {
    attributes: Vec<ScalarAttributeType>,
    property_types: PropertyTypes,
    config_dir_path: Option<PathBuf>,
}

impl PixtureMixerBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn attributes(&mut self, attributes: &[ScalarAttributeType]) -> &mut Self {
        self.attributes = attributes.to_vec();
        self
    }

    pub fn property_types(&mut self, properties: &PropertyTypes) -> &mut Self {
        self.property_types = properties.clone();
        self
    }

    pub fn config_dir_path(&mut self, path: &Path) -> &mut Self {
        self.config_dir_path = Some(path.to_path_buf());
        self
    }

    pub fn build(&self) -> Rc<MixtureMixer> {
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);

        let file_manager = StorageManagerBuilder::new()
            .last_file_key("palette_mixer::session")
            .tooltip_text(
                "reset",
                "Reset the mixer in preparation for a new mixing session",
            )
            .build();

        let change_notifier = ChangedCondnsNotifier::new(MixtureMixer::SAV_NOT_HAS_TARGET);

        let notes_entry = gtk::Entry::builder().build();

        let hue_wheel = GtkHueWheelBuilder::new()
            .attributes(&self.attributes)
            .menu_item_specs(&[(
                "info",
                (
                    "Paint Information",
                    None,
                    Some("Display information for the indicated paint"),
                )
                    .into(),
                SAV_HOVER_OK,
            )])
            .build();

        let list_spec = MixtureListViewSpec::new(&self.attributes, &self.property_types);
        let list_view = ListViewWithPopUpMenuBuilder::new()
            .menu_items(vec![(
                "info",
                (
                    "Paint Information",
                    None,
                    Some("Display information for the indicated paint."),
                )
                    .into(),
                SAV_HOVER_OK,
            )])
            .build(&list_spec);

        let mix_entry = MixtureEntry::new(&self.attributes);

        let range_paint_spinner_box = PartsSpinButtonBox::new("Paints", 16, true);

        let mixture_display_dialog_manager = MixtureDisplayDialogManagerBuilder::new(&vbox)
            .attributes(&self.attributes)
            .properties(&self.property_types)
            .build();

        let paint_display_dialog_manager = PaintDisplayDialogManagerBuilder::new(&vbox)
            .attributes(&self.attributes)
            .property_types(&self.property_types)
            .build();

        let mut builder = PaintRangeManagerBuilder::new();
        builder
            .attributes(&self.attributes)
            .property_types(&self.property_types)
            .change_notifier(&change_notifier);

        if let Some(ref config_dir_path) = self.config_dir_path {
            builder.loaded_files_data_path(&config_dir_path.join("paint_series_files"));
        }

        let paint_range_manager = builder.build();

        let persistent_window_btn = PersistentWindowButtonBuilder::new()
            .icon(&icons::series_paint::sized_image_or(24))
            .window_child(paint_range_manager.pwo())
            .window_title("Paint Series Manager")
            .window_geometry(Some("paint_series_manager"), (300, 200))
            .build();
        let button_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        button_box.pack_start(persistent_window_btn.pwo(), false, false, 0);

        #[cfg(feature = "targeted_mixtures")]
        let mut builder = PaintStandardsManagerBuilder::new();
        #[cfg(feature = "targeted_mixtures")]
        {
            builder
                .attributes(&self.attributes)
                .property_types(&self.property_types)
                .change_notifier(&change_notifier);
            if let Some(ref config_dir_path) = self.config_dir_path {
                builder.loaded_files_data_path(&config_dir_path.join("paint_standards_files"));
            }
        }

        #[cfg(feature = "targeted_mixtures")]
        let paint_standards_manager = builder.build();

        #[cfg(feature = "targeted_mixtures")]
        paint_standards_manager.update_popup_condns(MaskedCondns {
            condns: MixtureMixer::SAV_NOT_HAS_TARGET,
            mask: MixtureMixer::HAS_TARGET_MASK,
        });

        #[cfg(feature = "targeted_mixtures")]
        {
            let persistent_window_btn = PersistentWindowButtonBuilder::new()
                .icon(&icons::paint_standard::sized_image_or(24))
                .window_child(paint_standards_manager.pwo())
                .window_title("Paint Standards Manager")
                .window_geometry(Some("paint_standards_manager"), (300, 200))
                .build();
            button_box.pack_start(persistent_window_btn.pwo(), false, false, 0);
        }

        button_box.pack_start(file_manager.pwo(), true, true, 0);
        vbox.pack_start(&button_box, false, false, 0);

        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&gtk::Label::new(Some("Notes:")), false, false, 0);
        hbox.pack_start(&notes_entry, true, true, 0);
        vbox.pack_start(&hbox, false, false, 0);

        let paned = gtk::Paned::new(gtk::Orientation::Horizontal);
        paned.add1(hue_wheel.pwo());
        paned.add2(mix_entry.pwo());
        paned.set_position_from_recollections("basic paint factory h paned position", 200);
        vbox.pack_start(&paned, true, true, 0);

        let buttons = ConditionalWidgetGroupsBuilder::new()
            .widget_states_controlled(WidgetStatesControlled::Sensitivity)
            .change_notifier(&change_notifier)
            .build::<gtk::Button>();
        let button_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);

        let new_mix_btn = gtk::Button::builder()
            .label("New")
            .tooltip_text("Start mixing a new colour.")
            .build();
        buttons
            .add_widget("new_mix", &new_mix_btn, MixtureMixer::SAV_NOT_HAS_TARGET)
            .expect("Duplicate key or button: new_mis");
        button_box.pack_start(&new_mix_btn, true, true, 0);

        let accept_btn = gtk::Button::builder()
            .label("Accept")
            .tooltip_text("Accept the current mixtures and add it to the list of mixtures.")
            .build();

        #[cfg(feature = "targeted_mixtures")]
        let condns = MixtureMixer::SAV_HAS_COLOUR
            + MixtureMixer::SAV_HAS_TARGET
            + MixtureMixer::SAV_HAS_NAME;
        #[cfg(not(feature = "targeted_mixtures"))]
        let condns = MixtureMixer::SAV_HAS_COLOUR + MixtureMixer::SAV_HAS_NAME;
        buttons
            .add_widget("accept", &accept_btn, condns)
            .expect("Duplicate key or button: accept");
        button_box.pack_start(&accept_btn, true, true, 0);

        let cancel_btn = gtk::Button::builder()
            .label("Cancel")
            .tooltip_text("Cancel the current mixtures.")
            .build();
        #[cfg(feature = "targeted_mixtures")]
        let condns = MixtureMixer::SAV_HAS_TARGET;
        #[cfg(not(feature = "targeted_mixtures"))]
        let condns = MixtureMixer::SAV_HAS_NAME;
        buttons
            .add_widget("cancel", &cancel_btn, condns)
            .expect("Duplicate key or button: Cancel");
        button_box.pack_start(&cancel_btn, true, true, 0);

        let simplify_btn = gtk::Button::builder()
            .label("Simplify Parts")
            .tooltip_text("Simplify the parts currently allocated to paints.")
            .build();
        buttons
            .add_widget("simplify", &simplify_btn, MixtureMixer::SAV_HAS_COLOUR)
            .expect("Duplicate key or button: simplify parts");
        button_box.pack_start(&simplify_btn, true, true, 0);

        let zero_parts_btn = gtk::Button::builder()
            .label("Zero All Parts")
            .tooltip_text("Set the parts for all paints to zero.")
            .build();
        buttons
            .add_widget("zero_parts", &zero_parts_btn, MixtureMixer::SAV_HAS_COLOUR)
            .expect("Duplicate key or button: zero_parts");
        button_box.pack_start(&zero_parts_btn, true, true, 0);

        vbox.pack_start(&button_box, false, false, 0);
        vbox.pack_start(range_paint_spinner_box.pwo(), false, false, 0);
        vbox.pack_start(list_view.pwo(), true, true, 0);
        vbox.show_all();

        let mixture_mixer = Rc::new(MixtureMixer {
            vbox,
            file_manager,
            notes_entry,
            mixing_session: RefCell::new(LegacyMixingSession::new()),
            hue_wheel,
            list_view,
            attributes: self.attributes.clone(),
            // property_types: self.property_types.clone(),
            mix_entry,
            range_paint_spinner_box,
            change_notifier,
            paint_range_manager,
            #[cfg(feature = "targeted_mixtures")]
            paint_standards_manager,
            next_mix_id: Cell::new(1),
            mixture_display_dialog_manager: RefCell::new(mixture_display_dialog_manager),
            paint_display_dialog_manager: RefCell::new(paint_display_dialog_manager),
        });

        let change_notifier_c = mixture_mixer.change_notifier.clone();
        mixture_mixer
            .mix_entry
            .name_entry
            .connect_changed(move |entry| {
                let mut condns = MaskedCondns {
                    condns: 0,
                    mask: MixtureMixer::SAV_HAS_NAME,
                };
                if entry.text_length() > 0 {
                    condns.condns = MixtureMixer::SAV_HAS_NAME;
                };
                change_notifier_c.notify_changed_condns(condns);
            });

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer.notes_entry.connect_changed(move |entry| {
            let text = entry.text();
            mixture_mixer_c.mixing_session.borrow_mut().set_notes(&text);
            mixture_mixer_c.update_session_needs_saving();
            mixture_mixer_c.update_session_is_saveable();
        });

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .paint_range_manager
            .connect_add_paint(move |paint| mixture_mixer_c.add_range_paint(&paint));

        #[cfg(feature = "targeted_mixtures")]
        {
            use colour_math::IntoHCV;
            let mixture_mixer_c = Rc::clone(&mixture_mixer);
            mixture_mixer
                .paint_standards_manager
                .connect_set_as_target(move |paint| {
                    let name = paint.name();
                    let colour = paint.colour().into_hcv();
                    let notes = paint.notes();
                    mixture_mixer_c.start_new_targeted_mixture(name, notes, &colour);
                });
        }

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .range_paint_spinner_box
            .connect_contributions_changed(move || mixture_mixer_c.contributions_changed());

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .range_paint_spinner_box
            .connect_removal_requested(move |p| mixture_mixer_c.remove_range_paint(p));

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        #[cfg(not(feature = "targeted_mixtures"))]
        new_mix_btn.connect_clicked(move |_| mixture_mixer_c.start_new_mixture());
        #[cfg(feature = "targeted_mixtures")]
        new_mix_btn.connect_clicked(move |_| mixture_mixer_c.ask_start_new_targeted_mixture());

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        accept_btn.connect_clicked(move |_| mixture_mixer_c.accept_current_mixture());

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        cancel_btn.connect_clicked(move |_| mixture_mixer_c.cancel_current_mixture());

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        simplify_btn.connect_clicked(move |_| mixture_mixer_c.simplify_current_parts());

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        zero_parts_btn.connect_clicked(move |_| mixture_mixer_c.zero_all_parts());

        // FILE MANAGEMENT
        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .file_manager
            .connect_save(move |path| mixture_mixer_c.write_to_file(path));

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .file_manager
            .connect_load(move |path| mixture_mixer_c.read_from_file(path));

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .file_manager
            .connect_reset(move || mixture_mixer_c.full_reset());

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .list_view
            .connect_popup_menu_item("info", move |id, _| {
                let mixing_session = mixture_mixer_c.mixing_session.borrow();
                let mixture = mixing_session
                    .mixture(&id.unwrap())
                    .expect("programm error");
                mixture_mixer_c
                    .mixture_display_dialog_manager
                    .borrow_mut()
                    .display_mixture(mixture);
            });

        let mixture_mixer_c = Rc::clone(&mixture_mixer);
        mixture_mixer
            .hue_wheel
            .connect_popup_menu_item("info", move |id| {
                let mixing_session = mixture_mixer_c.mixing_session.borrow();
                if let Some(mixture) = mixing_session.mixture(id) {
                    mixture_mixer_c
                        .mixture_display_dialog_manager
                        .borrow_mut()
                        .display_mixture(mixture);
                } else if let Ok(paint) = mixture_mixer_c
                    .paint_range_manager
                    .find_range_paint(id, None)
                {
                    mixture_mixer_c
                        .paint_display_dialog_manager
                        .borrow_mut()
                        .display_paint(&paint);
                } else {
                    #[cfg(feature = "targeted_mixtures")]
                    if let Ok(standard) = mixture_mixer_c
                        .paint_standards_manager
                        .find_range_paint(id, None)
                    {
                        mixture_mixer_c
                            .paint_display_dialog_manager
                            .borrow_mut()
                            .display_paint(&standard);
                    } else {
                        mixture_mixer_c.inform_user("Unknown paint", None);
                    }
                    #[cfg(not(feature = "targeted_mixtures"))]
                    mixture_mixer_c.inform_user("Unknown paint", None);
                }
            });

        mixture_mixer
    }
}

#[cfg(feature = "targeted_mixtures")]
#[derive(PWO)]
struct TargetPaintEntry {
    vbox: gtk::Box,
    name_entry: gtk::Entry,
    notes_entry: gtk::Entry,
    colour_editor: Rc<ColourEditor>,
}

#[cfg(feature = "targeted_mixtures")]
impl TargetPaintEntry {
    fn new(attributes: &[ScalarAttributeType]) -> Self {
        // TODO: remember auto match on paste value
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);

        let name_entry = gtk::Entry::builder().hexpand(true).build();
        let notes_entry = gtk::Entry::builder().hexpand(true).build();
        let colour_editor = ColourEditorBuilder::new().attributes(attributes).build();

        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&gtk::Label::new(Some(" Name:")), false, false, 0);
        hbox.pack_start(&name_entry, true, true, 0);
        vbox.pack_start(&hbox, false, false, 0);

        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&gtk::Label::new(Some("Notes:")), false, false, 0);
        hbox.pack_start(&notes_entry, true, true, 0);
        vbox.pack_start(&hbox, false, false, 0);
        vbox.pack_start(colour_editor.pwo(), true, true, 0);
        vbox.show_all();

        Self {
            vbox,
            name_entry,
            notes_entry,
            colour_editor,
        }
    }

    fn name(&self) -> String {
        self.name_entry.text().to_string()
    }

    fn notes(&self) -> String {
        self.notes_entry.text().to_string()
    }

    fn rgb(&self) -> RGB<u64> {
        self.colour_editor.rgb()
    }
}
