// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.
use std::{
    cell::RefCell,
    collections::HashMap,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
};

use gtk3_ext::{
    gtk::{self, prelude::*},
    gtkx::{
        dialog_user::TopGtkWindow,
        list::{ListViewWithPopUpMenu, ListViewWithPopUpMenuBuilder},
        menu::MenuItemSpec,
        paned::RememberPosition,
    },
    sav_state::{ChangedCondnsNotifier, MaskedCondns, SAV_HOVER_OK},
    wrapper::*,
};

use recollections::{recall, remember};

use colour_math::{HCV, ScalarAttributeType};
use colour_math_beigui::MakeColouredShape;
use colour_math_gtk::{colour::GdkColour, hue_wheel::GtkHueWheel};
use gtk3_ext::gtkx::notebook::TabRemoveLabelBuilder;

use epaint::{
    PaintRangeId,
    legacy_paint::LegacyRangePaint,
    legacy_paint_range::{LegacyPaintRange, LegacyRangePaintFinder},
    properties::PropertyTypes,
};

use crate::{
    icons,
    list::{PaintListRow, PaintListViewSpec},
    sav_state::SAV_NOT_HAS_TARGET,
};

pub mod display;

use crate::range::display::*;

type PaintActionCallback = Box<dyn Fn(LegacyRangePaint)>;

#[derive(PWO, Wrapper)]
struct RangePage {
    paned: gtk::Paned,
    paint_series: LegacyPaintRange,
    hue_wheel: Rc<GtkHueWheel>,
    list_view: Rc<ListViewWithPopUpMenu>,
    callbacks: RefCell<HashMap<String, Vec<PaintActionCallback>>>,
}

#[derive(Clone)]
struct RangePageBuilder {
    attributes: Vec<ScalarAttributeType>,
    property_types: PropertyTypes,
    menu_items: Vec<(&'static str, MenuItemSpec, u64)>,
    selection_mode: gtk::SelectionMode,
}

impl Default for RangePageBuilder {
    fn default() -> Self {
        Self {
            attributes: vec![],
            property_types: PropertyTypes(vec![]),
            menu_items: vec![],
            selection_mode: gtk::SelectionMode::None,
        }
    }
}

impl RangePageBuilder {
    fn new() -> Self {
        Self::default()
    }

    fn attributes(&mut self, attributes: &[ScalarAttributeType]) -> &mut Self {
        self.attributes = attributes.to_vec();
        self
    }

    fn property_types(&mut self, property_types: &PropertyTypes) -> &mut Self {
        self.property_types = property_types.clone();
        self
    }

    fn menu_items(&mut self, menu_items: &[(&'static str, MenuItemSpec, u64)]) -> &mut Self {
        self.menu_items = menu_items.to_vec();
        self
    }

    fn selection_mode(&mut self, selection_mode: gtk::SelectionMode) -> &mut Self {
        self.selection_mode = selection_mode;
        self
    }

    fn build(&self, paint_series: LegacyPaintRange) -> Rc<RangePage> {
        let paned = gtk::Paned::builder().build();
        paned.set_position_from_recollections("SeriesPage:paned_position", 200);

        let hue_wheel = GtkHueWheel::builder()
            .menu_item_specs(&self.menu_items)
            .attributes(&self.attributes)
            .build();

        let list_spec = PaintListViewSpec::new(&self.attributes, &self.property_types);
        let list_view = ListViewWithPopUpMenuBuilder::new()
            .menu_items(self.menu_items.to_vec())
            .id_field(2)
            .selection_mode(self.selection_mode)
            .build(&list_spec);
        for paint in paint_series.range_paints() {
            hue_wheel.add_item(paint.coloured_shape());
            let row = paint.row(&self.attributes);
            list_view.add_row(&row);
        }
        let scrolled_window = gtk::ScrolledWindow::builder().build();
        scrolled_window.add(list_view.pwo());

        paned.add1(hue_wheel.pwo());
        paned.add2(&scrolled_window);

        let range_page = Rc::new(RangePage {
            paned,
            paint_series,
            hue_wheel,
            list_view,
            callbacks: RefCell::new(HashMap::new()),
        });

        for (name, _, _) in self.menu_items.iter() {
            let rp_c = Rc::clone(&range_page);
            let item_name_c = (*name).to_string();
            range_page
                .hue_wheel
                .connect_popup_menu_item(name, move |id| {
                    rp_c.invoke_named_callback(&item_name_c, id)
                });
            let rp_c = Rc::clone(&range_page);
            let item_name_c = (*name).to_string();
            range_page
                .list_view
                .connect_popup_menu_item(name, move |id, selected_ids| {
                    if let Some(selected_ids) = selected_ids {
                        for selected_id in &selected_ids {
                            rp_c.invoke_named_callback(&item_name_c, selected_id)
                        }
                    } else if let Some(id) = &id {
                        rp_c.invoke_named_callback(&item_name_c, id)
                    }
                });
            range_page
                .callbacks
                .borrow_mut()
                .insert((*name).to_string(), vec![]);
        }

        range_page
    }
}

impl RangePage {
    fn series_id(&self) -> &PaintRangeId {
        self.paint_series.range_id()
    }

    fn update_popup_condns(&self, changed_condns: MaskedCondns) {
        self.hue_wheel.update_popup_condns(changed_condns);
        self.list_view.update_popup_condns(changed_condns);
    }

    fn connect_popup_menu_item<F: Fn(LegacyRangePaint) + 'static>(&self, name: &str, callback: F) {
        self.callbacks
            .borrow_mut()
            .get_mut(name)
            .expect("invalid name")
            .push(Box::new(callback));
    }

    fn invoke_named_callback(&self, item: &str, id: &str) {
        if let Some(colln_paint) = self.paint_series.get_range_paint(id) {
            for callback in self
                .callbacks
                .borrow()
                .get(item)
                .expect("invalid name")
                .iter()
            {
                callback(colln_paint.clone())
            }
        }
    }

    fn set_target_colour(&self, rgb: Option<&impl GdkColour>) {
        self.hue_wheel.set_target_colour(rgb);
    }
}

#[derive(PWO, Wrapper)]
struct RangeBinder {
    notebook: gtk::Notebook,
    pages: RefCell<Vec<(Rc<RangePage>, PathBuf)>>,
    range_page_builder: RangePageBuilder,
    menu_items: Vec<(&'static str, MenuItemSpec, u64)>,
    target_colour: RefCell<Option<HCV>>,
    callbacks: RefCell<HashMap<String, Vec<PaintActionCallback>>>,
    loaded_files_data_path: Option<PathBuf>,
}

impl RangeBinder {
    fn new(
        menu_items: &[(&'static str, MenuItemSpec, u64)],
        attributes: &[ScalarAttributeType],
        property_types: &PropertyTypes,
        loaded_files_data_path: Option<PathBuf>,
        selection_mode: gtk::SelectionMode,
    ) -> Rc<Self> {
        let notebook = gtk::Notebook::builder().enable_popup(true).build();
        let pages = RefCell::new(vec![]);

        let mut hash_map: HashMap<String, Vec<PaintActionCallback>> = HashMap::new();
        for menu_item in menu_items.iter() {
            let item_name = menu_item.0;
            hash_map.insert(item_name.to_string(), vec![]);
        }
        let callbacks = RefCell::new(hash_map);

        let mut range_page_builder = RangePageBuilder::new();
        range_page_builder
            .attributes(attributes)
            .property_types(property_types)
            .menu_items(menu_items)
            .selection_mode(selection_mode);

        let binder = Rc::new(Self {
            notebook,
            pages,
            range_page_builder,
            menu_items: menu_items.to_vec(),
            target_colour: RefCell::new(None),
            callbacks,
            loaded_files_data_path,
        });

        for path_buf in &binder.read_loaded_file_paths() {
            if let Err(err) = binder.add_range_from_file(path_buf) {
                binder.report_error("Error preloading:", &err);
            }
        }
        binder.write_loaded_file_paths();

        binder
    }

    fn binary_search_range_id(&self, sid: &PaintRangeId) -> Result<usize, usize> {
        self.pages
            .borrow()
            .binary_search_by_key(sid, |(page, _)| page.series_id().clone())
    }

    fn find_file_path(&self, path: &Path) -> Option<usize> {
        for (index, (_, page_path)) in self.pages.borrow().iter().enumerate() {
            if path == page_path {
                return Some(index);
            }
        }
        None
    }

    fn update_popup_condns(&self, changed_condns: MaskedCondns) {
        for (page, _) in self.pages.borrow().iter() {
            page.update_popup_condns(changed_condns)
        }
    }

    fn connect_popup_menu_item<F: Fn(LegacyRangePaint) + 'static>(&self, name: &str, callback: F) {
        self.callbacks
            .borrow_mut()
            .get_mut(name)
            .expect("invalid name")
            .push(Box::new(callback));
    }

    fn invoke_named_callback(&self, item: &str, colln_paint: LegacyRangePaint) {
        for callback in self
            .callbacks
            .borrow()
            .get(item)
            .expect("invalid name")
            .iter()
        {
            callback(colln_paint.clone())
        }
    }

    #[cfg(feature = "targeted_mixtures")]
    fn set_target_colour(&self, colour: Option<&impl GdkColour>) {
        if let Some(colour) = colour {
            *self.target_colour.borrow_mut() = Some(colour.into_hcv());
            for (page, _) in self.pages.borrow().iter() {
                page.set_target_colour(Some(colour));
            }
        } else {
            *self.target_colour.borrow_mut() = None;
            for (page, _) in self.pages.borrow().iter() {
                page.set_target_colour(Option::<&HCV>::None);
            }
        }
    }

    fn remove_range_at_index(&self, index: usize) {
        let page = self.pages.borrow_mut().remove(index);
        let page_num = self.notebook.page_num(page.0.pwo());
        self.notebook.remove_page(page_num);
    }

    fn remove_range(&self, series_id: &PaintRangeId) {
        let question = format!("Confirm remove '{series_id}'?");
        if self.ask_confirm_action(&question, None) {
            if let Ok(index) = self.binary_search_range_id(series_id) {
                self.remove_range_at_index(index)
            } else {
                panic!("attempt to remove non existent range")
            }
        }
    }

    fn read_loaded_file_paths(&self) -> Vec<PathBuf> {
        if let Some(loaded_files_data_path) = &self.loaded_files_data_path
            && loaded_files_data_path.exists()
        {
            let mut file = File::open(loaded_files_data_path).expect("unrecoverable");
            let mut string = String::new();
            file.read_to_string(&mut string).expect("unrecoverable");
            return string.lines().map(PathBuf::from).collect();
        }
        vec![]
    }

    fn write_loaded_file_paths(&self) {
        if let Some(loaded_files_data_path) = &self.loaded_files_data_path {
            let mut string = String::new();
            for (_, path_buf) in self.pages.borrow().iter() {
                string += (path_utilities::path_to_string(path_buf) + "\n").as_str();
            }
            let mut file = File::create(loaded_files_data_path).expect("unrecoverable");
            file.write_all(&string.into_bytes()).expect("unrecoverable");
        }
    }
}

trait RcRangeBinder {
    fn add_range(&self, new_series: LegacyPaintRange, path: &Path) -> Result<(), crate::Error>;
    fn add_range_from_file(&self, path: &Path) -> Result<(), crate::Error>;
}

impl RcRangeBinder for Rc<RangeBinder> {
    fn add_range(&self, new_range: LegacyPaintRange, path: &Path) -> Result<(), crate::Error> {
        match self.binary_search_range_id(new_range.range_id()) {
            Ok(_) => Err(crate::Error::GeneralError(format!(
                "{}: Range already in binder",
                new_range.range_id()
            ))),
            Err(index) => {
                let l_text = format!(
                    "{}\n{}",
                    new_range.range_id().range_name,
                    new_range.range_id().proprietor,
                );
                let tt_text = format!(
                    "Remove {} ({}) from the tool kit",
                    new_range.range_id().range_name,
                    new_range.range_id().proprietor,
                );
                let label = TabRemoveLabelBuilder::new()
                    .label_text(l_text.as_str())
                    .tooltip_text(tt_text.as_str())
                    .build();
                let self_c = Rc::clone(self);
                let sid = new_range.range_id().clone();
                label.connect_remove_page(move || self_c.remove_range(&sid));
                let l_text = format!(
                    "{} ({})",
                    new_range.range_id().range_name,
                    new_range.range_id().proprietor,
                );
                let menu_label = gtk::Label::new(Some(l_text.as_str()));
                let new_page = self.range_page_builder.build(new_range);
                if let Some(colour) = self.target_colour.borrow().as_ref() {
                    new_page.set_target_colour(Some(colour));
                };
                for menu_item in self.menu_items.iter() {
                    let self_c = Rc::clone(self);
                    let item_name_c = menu_item.0.to_string();
                    new_page.connect_popup_menu_item(menu_item.0, move |paint| {
                        self_c.invoke_named_callback(&item_name_c, paint)
                    });
                }
                self.notebook.insert_page_menu(
                    new_page.pwo(),
                    Some(label.pwo()),
                    Some(&menu_label),
                    Some(index as u32),
                );
                self.notebook.show_all();
                self.pages
                    .borrow_mut()
                    .insert(index, (new_page, path.to_path_buf()));
                Ok(())
            }
        }
    }

    fn add_range_from_file(&self, path: &Path) -> Result<(), crate::Error> {
        if self.find_file_path(path).is_some() {
            let msg = format!("{}: is already loaded", path.to_string_lossy());
            return Err(crate::Error::DuplicateFile(msg));
        }
        let mut file = File::open(path)?;
        let new_series = match LegacyPaintRange::read(&mut file) {
            Ok(series) => series,
            Err(err) => return Err(crate::Error::APaintError(err)),
        };
        self.add_range(new_series, path)?;
        Ok(())
    }
}

impl LegacyRangePaintFinder for RangeBinder {
    fn find_range_paint(
        &self,
        paint_key: &str,
        series_id: Option<&PaintRangeId>,
    ) -> epaint::Result<LegacyRangePaint> {
        if let Some(series_id) = series_id {
            let series_id_c = series_id.clone();
            let bsr = self
                .pages
                .borrow()
                .binary_search_by_key(&series_id_c, |(page, _)| page.series_id().clone());
            match bsr {
                Ok(index) => match self.pages.borrow()[index]
                    .0
                    .paint_series
                    .get_range_paint(paint_key)
                {
                    Some(colln_paint) => Ok(colln_paint),
                    None => Err(epaint::Error::UnknownPaint(
                        series_id.clone(),
                        paint_key.to_string(),
                    )),
                },
                Err(_) => Err(epaint::Error::UnknownSeries(series_id.clone())),
            }
        } else {
            for page in self.pages.borrow().iter() {
                if let Some(colln_paint) = page.0.paint_series.get_range_paint(paint_key) {
                    return Ok(colln_paint);
                }
            }
            Err(epaint::Error::NotFound(paint_key.to_string()))
        }
    }
}

#[derive(PWO, Wrapper)]
pub struct PaintRangeManager {
    vbox: gtk::Box,
    binder: Rc<RangeBinder>,
    display_dialog_manager: Rc<PaintDisplayDialogManager<gtk::Box>>,
    add_paint_callbacks: RefCell<Vec<PaintActionCallback>>,
}

impl PaintRangeManager {
    fn load_range_from_file(&self) -> Result<(), crate::Error> {
        let last_file = recall("PaintRangeManager::last_loaded_file");
        let last_file = last_file.as_deref();
        if let Some(path) = self.ask_file_path(Some("Paint Range File Name:"), last_file, true) {
            let abs_path = path_utilities::expand_home_dir_or_mine(&path).canonicalize()?;
            self.binder.add_range_from_file(&abs_path)?;
            let path_text = path_utilities::path_to_string(&abs_path);
            remember("PaintRangeManager::last_loaded_file", &path_text);
            self.binder.write_loaded_file_paths();
        };
        Ok(())
    }

    fn display_paint_information(&self, range_paint: &LegacyRangePaint) {
        self.display_dialog_manager.display_paint(range_paint);
    }

    fn inform_add_paint(&self, range_paint: &LegacyRangePaint) {
        for callback in self.add_paint_callbacks.borrow().iter() {
            callback(range_paint.clone());
        }
    }

    pub fn connect_add_paint<F: Fn(LegacyRangePaint) + 'static>(&self, callback: F) {
        self.add_paint_callbacks
            .borrow_mut()
            .push(Box::new(callback));
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn set_target_colour(&self, colour: Option<&impl GdkColour>) {
        self.binder.set_target_colour(colour);
        self.display_dialog_manager.set_target_colour(colour);
    }

    pub fn update_popup_condns(&self, changed_condns: MaskedCondns) {
        self.binder.update_popup_condns(changed_condns);
    }
}

impl LegacyRangePaintFinder for PaintRangeManager {
    fn find_range_paint(
        &self,
        paint_key: &str,
        series_id: Option<&PaintRangeId>,
    ) -> epaint::Result<LegacyRangePaint> {
        self.binder.find_range_paint(paint_key, series_id)
    }
}

#[derive(Default)]
pub struct PaintRangeManagerBuilder {
    attributes: Vec<ScalarAttributeType>,
    property_types: PropertyTypes,
    loaded_files_data_path: Option<PathBuf>,
    change_notifier: ChangedCondnsNotifier,
}

impl PaintRangeManagerBuilder {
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

    pub fn change_notifier(&mut self, change_notifier: &ChangedCondnsNotifier) -> &mut Self {
        self.change_notifier = change_notifier.clone();
        self
    }

    pub fn loaded_files_data_path(&mut self, path: &Path) -> &mut Self {
        self.loaded_files_data_path = Some(path.to_path_buf());
        self
    }

    pub fn build(&self) -> Rc<PaintRangeManager> {
        let menu_items = &[
            (
                "info",
                (
                    "Paint Information",
                    None,
                    Some("Display information for the indicated paint"),
                )
                    .into(),
                SAV_HOVER_OK,
            ),
            (
                "add",
                (
                    "Add",
                    None,
                    Some("Add the indicated paint to the mixer/palette"),
                )
                    .into(),
                SAV_HOVER_OK,
            ),
        ];
        let binder = RangeBinder::new(
            menu_items,
            &self.attributes,
            &self.property_types,
            self.loaded_files_data_path.clone(),
            gtk::SelectionMode::Multiple,
        );
        let load_file_btn = gtk::Button::builder()
            .image(&icons::series_paint_load::sized_image_or(24).upcast::<gtk::Widget>())
            .tooltip_text("Load a paint range from a file.")
            .build();
        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&load_file_btn, false, false, 0);
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
        vbox.pack_start(&hbox, false, false, 0);
        vbox.pack_start(binder.pwo(), true, true, 0);
        vbox.show_all();
        let display_dialog_manager = PaintDisplayDialogManagerBuilder::new(&vbox)
            .attributes(&self.attributes)
            .property_types(&self.property_types)
            .change_notifier(&self.change_notifier)
            .buttons(&[(0, "Add", Some("Add this paint to the mixer/palette"), 0)])
            .build();

        let psm = Rc::new(PaintRangeManager {
            vbox,
            binder,
            display_dialog_manager,
            add_paint_callbacks: RefCell::new(vec![]),
        });

        let psm_c = Rc::clone(&psm);
        psm.binder
            .connect_popup_menu_item("info", move |paint| psm_c.display_paint_information(&paint));

        let psm_c = Rc::clone(&psm);
        psm.binder
            .connect_popup_menu_item("add", move |paint| psm_c.inform_add_paint(&paint));

        let psm_c = Rc::clone(&psm);
        psm.display_dialog_manager
            .connect_action_button(0, move |paint| psm_c.inform_add_paint(&paint));

        let psm_c = Rc::clone(&psm);
        load_file_btn.connect_clicked(move |_| {
            if let Err(err) = psm_c.load_range_from_file() {
                psm_c.report_error("Load file failed.", &err);
            }
        });

        psm
    }
}

#[derive(PWO, Wrapper)]
pub struct PaintStandardsManager {
    vbox: gtk::Box,
    binder: Rc<RangeBinder>,
    display_dialog_manager: Rc<PaintDisplayDialogManager<gtk::Box>>,
    set_as_target_callbacks: RefCell<Vec<PaintActionCallback>>,
}

impl PaintStandardsManager {
    fn load_series_from_file(&self) -> Result<(), crate::Error> {
        let last_file = recall("PaintStandardsManager::last_loaded_file");
        let last_file = last_file.as_deref();
        if let Some(path) = self.ask_file_path(Some("Paint Standard's File Name:"), last_file, true)
        {
            let abs_path = path_utilities::expand_home_dir_or_mine(&path).canonicalize()?;
            self.binder.add_range_from_file(&abs_path)?;
            let path_text = path_utilities::path_to_string(&abs_path);
            remember("PaintStandardsManager::last_loaded_file", &path_text);
            self.binder.write_loaded_file_paths();
        };
        Ok(())
    }

    fn display_paint_information(&self, range_paint: &LegacyRangePaint) {
        self.display_dialog_manager.display_paint(range_paint);
    }

    fn inform_set_as_target(&self, range_paint: &LegacyRangePaint) {
        for callback in self.set_as_target_callbacks.borrow().iter() {
            callback(range_paint.clone());
        }
    }

    pub fn connect_set_as_target<F: Fn(LegacyRangePaint) + 'static>(&self, callback: F) {
        self.set_as_target_callbacks
            .borrow_mut()
            .push(Box::new(callback));
    }

    pub fn update_popup_condns(&self, changed_condns: MaskedCondns) {
        self.binder.update_popup_condns(changed_condns);
    }
}

impl LegacyRangePaintFinder for PaintStandardsManager {
    fn find_range_paint(
        &self,
        paint_key: &str,
        series_id: Option<&PaintRangeId>,
    ) -> epaint::Result<LegacyRangePaint> {
        self.binder.find_range_paint(paint_key, series_id)
    }
}

#[derive(Default)]
pub struct PaintStandardsManagerBuilder {
    attributes: Vec<ScalarAttributeType>,
    property_types: PropertyTypes,
    loaded_files_data_path: Option<PathBuf>,
    change_notifier: ChangedCondnsNotifier,
}

impl PaintStandardsManagerBuilder {
    // TODO: Turn off set as target from dialog when target already set
    pub fn new() -> Self {
        Self::default()
    }

    pub fn attributes(&mut self, attributes: &[ScalarAttributeType]) -> &mut Self {
        self.attributes = attributes.to_vec();
        self
    }

    pub fn property_types(&mut self, property_types: &PropertyTypes) -> &mut Self {
        self.property_types = property_types.clone();
        self
    }

    pub fn change_notifier(&mut self, change_notifier: &ChangedCondnsNotifier) -> &mut Self {
        self.change_notifier = change_notifier.clone();
        self
    }

    pub fn loaded_files_data_path(&mut self, path: &Path) -> &mut Self {
        self.loaded_files_data_path = Some(path.to_path_buf());
        self
    }

    pub fn build(&self) -> Rc<PaintStandardsManager> {
        let menu_items = &[
            (
                "info",
                (
                    "Paint Information",
                    None,
                    Some("Display information for the indicated paint"),
                )
                    .into(),
                SAV_HOVER_OK,
            ),
            (
                "set target",
                (
                    "Set As Target",
                    None,
                    Some("Set the indicated standard as the target in the mixer"),
                )
                    .into(),
                SAV_HOVER_OK + SAV_NOT_HAS_TARGET,
            ),
        ];
        let binder = RangeBinder::new(
            menu_items,
            &self.attributes,
            &self.property_types,
            self.loaded_files_data_path.clone(),
            gtk::SelectionMode::None,
        );
        let load_file_btn = gtk::Button::builder()
            .image(&icons::paint_standard_load::sized_image_or(24).upcast::<gtk::Widget>())
            .tooltip_text("Load a paint standards range from a file.")
            .build();
        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hbox.pack_start(&load_file_btn, false, false, 0);
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
        vbox.pack_start(&hbox, false, false, 0);
        vbox.pack_start(binder.pwo(), true, true, 0);
        vbox.show_all();
        let display_dialog_manager = PaintDisplayDialogManager::builder(&vbox)
            .attributes(&self.attributes)
            .property_types(&self.property_types)
            .change_notifier(&self.change_notifier)
            .buttons(&[(
                0,
                "Set as Target",
                Some("Set this colour as the mixer target"),
                SAV_NOT_HAS_TARGET,
            )])
            .build();

        let psm = Rc::new(PaintStandardsManager {
            vbox,
            binder,
            display_dialog_manager,
            set_as_target_callbacks: RefCell::new(vec![]),
        });

        let psm_c = Rc::clone(&psm);
        psm.binder
            .connect_popup_menu_item("info", move |paint| psm_c.display_paint_information(&paint));

        let psm_c = Rc::clone(&psm);
        psm.binder
            .connect_popup_menu_item("set target", move |paint| {
                psm_c.inform_set_as_target(&paint)
            });

        let psm_c = Rc::clone(&psm);
        psm.display_dialog_manager
            .connect_action_button(0, move |paint| psm_c.inform_set_as_target(&paint));

        let psm_c = Rc::clone(&psm);
        load_file_btn.connect_clicked(move |_| {
            if let Err(err) = psm_c.load_series_from_file() {
                psm_c.report_error("Load file failed.", &err);
            }
        });

        psm
    }
}
