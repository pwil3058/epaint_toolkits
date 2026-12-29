// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::fs::File;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};

use path_utilities::absolute_path_buf;

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math::{Colour, HCV, ScalarAttributeType};
use colour_math_beigui::ColourAttributeType;

use epaint::PaintRangeId;
use epaint::new_paint::RangePaint;
use epaint::new_paint_range::{PaintRange, RangePaintFinder};
use epaint::paint_medium::PaintMedium;

use crate::{ButtonBar, ButtonItem, ContextMenu, PaintHueWheel, PaintRangeTable};

const FILES_RECOLLECTION_KEY: &str = "epaint.manager.paints.files";
const LAST_FILE_RECOLLECTION_KEY: &str = "epaint.manager.paints.last_file";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeToolbarOp {
    LoadRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeItemOp {
    AddToPalette,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeManagerAction<M: PaintMedium> {
    None,
    LoadRangeRequested,
    InspectPaint(RangePaint<M>),
    AddToPalette(RangePaint<M>),
    SetAsTarget(RangePaint<M>),
}

#[derive(Debug)]
pub struct LoadedRangePage<M: PaintMedium> {
    pub paint_range: PaintRange<M>,
    pub file_path: PathBuf,
    pub table: PaintRangeTable<M, RangeItemOp>,
    pub hue_wheel: PaintHueWheel<RangeItemOp>,
}

impl<M: PaintMedium> LoadedRangePage<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn builder(paint_range: PaintRange<M>, file_path: PathBuf) -> LoadedRangePageBuilder<M> {
        LoadedRangePageBuilder::new(paint_range, file_path)
    }

    pub fn range_id(&self) -> &PaintRangeId {
        self.paint_range.range_id()
    }

    pub fn tab_title(&self) -> String {
        let id = self.range_id();
        if id.proprietor.is_empty() {
            id.name.clone()
        } else {
            format!("{} ({})", id.name, id.proprietor)
        }
    }

    pub fn set_target_colour(&mut self, colour: Option<&HCV>) {
        self.hue_wheel.wheel.set_target_colour(colour);
    }
}

pub struct LoadedRangePageBuilder<M: PaintMedium> {
    paint_range: PaintRange<M>,
    file_path: PathBuf,
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    target_colour: Option<HCV>,
}

impl<M: PaintMedium> LoadedRangePageBuilder<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn new(paint_range: PaintRange<M>, file_path: PathBuf) -> Self {
        Self {
            paint_range,
            file_path,
            table_width: None,
            table_attr_types: None,
            wheel_attr_types: None,
            target_colour: None,
        }
    }

    pub fn table_width(&mut self, width: UFDRNum) -> &mut Self {
        self.table_width = Some(width);
        self
    }

    pub fn table_attr_types(&mut self, attr_types: Option<&[ColourAttributeType]>) -> &mut Self {
        self.table_attr_types = attr_types.map(<[ColourAttributeType]>::to_vec);
        self
    }

    pub fn wheel_attr_types(&mut self, attr_types: Option<&[ScalarAttributeType]>) -> &mut Self {
        self.wheel_attr_types = attr_types.map(<[ScalarAttributeType]>::to_vec);
        self
    }

    pub fn target_colour(&mut self, colour: Option<&HCV>) -> &mut Self {
        self.target_colour = colour.copied();
        self
    }

    pub fn build(&self) -> LoadedRangePage<M> {
        let mut table_builder = PaintRangeTable::<M, RangeItemOp>::builder();
        table_builder
            .context_menu(ContextMenu::new().item("Add to Palette", RangeItemOp::AddToPalette));
        if let Some(width) = self.table_width {
            table_builder.width(width);
        }
        if let Some(ref attr_types) = self.table_attr_types {
            table_builder.attr_types(attr_types);
        }
        let table = table_builder.build(self.paint_range.clone());

        let mut wheel_builder = PaintHueWheel::builder();
        wheel_builder
            .context_menu(ContextMenu::new().item("Add to Palette", RangeItemOp::AddToPalette));
        if let Some(ref attr_types) = self.wheel_attr_types {
            wheel_builder.scalar_attributes(attr_types);
        }
        let mut hue_wheel = wheel_builder.build();

        for paint in self.paint_range.paints() {
            hue_wheel.add_paint(paint);
        }
        if let Some(ref target) = self.target_colour {
            hue_wheel.wheel.set_target_colour(Some(target));
        }

        LoadedRangePage {
            paint_range: self.paint_range.clone(),
            file_path: self.file_path.clone(),
            table,
            hue_wheel,
        }
    }
}

#[derive(Debug)]
pub enum RangePageSlot<M: PaintMedium> {
    Unloaded {
        file_path: PathBuf,
        tab_title: String,
    },
    Loaded(LoadedRangePage<M>),
}

impl<M: PaintMedium> RangePageSlot<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn file_path(&self) -> &Path {
        match self {
            RangePageSlot::Unloaded { file_path, .. } => file_path,
            RangePageSlot::Loaded(page) => &page.file_path,
        }
    }

    pub fn tab_title(&self) -> String {
        match self {
            RangePageSlot::Unloaded { tab_title, .. } => tab_title.clone(),
            RangePageSlot::Loaded(page) => page.tab_title(),
        }
    }

    pub fn as_loaded(&self) -> Option<&LoadedRangePage<M>> {
        match self {
            RangePageSlot::Loaded(page) => Some(page),
            RangePageSlot::Unloaded { .. } => None,
        }
    }

    pub fn as_loaded_mut(&mut self) -> Option<&mut LoadedRangePage<M>> {
        match self {
            RangePageSlot::Loaded(page) => Some(page),
            RangePageSlot::Unloaded { .. } => None,
        }
    }
}

#[derive(Debug)]
pub struct PaintRangeManager<M: PaintMedium> {
    pub pages: Vec<RangePageSlot<M>>,
    pub active_tab: usize,
    pub target_colour: Option<HCV>,
    pub has_target: bool,
    pub toolbar: ButtonBar<RangeToolbarOp>,
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    pub status_message: String,
}

impl<M: PaintMedium> PaintRangeManager<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn builder() -> PaintRangeManagerBuilder<M> {
        PaintRangeManagerBuilder::default()
    }

    fn build_page(&self, paint_range: PaintRange<M>, path: PathBuf) -> LoadedRangePage<M> {
        let mut builder = LoadedRangePage::builder(paint_range, path);
        if let Some(width) = self.table_width {
            builder.table_width(width);
        }
        builder
            .table_attr_types(self.table_attr_types.as_deref())
            .wheel_attr_types(self.wheel_attr_types.as_deref())
            .target_colour(self.target_colour.as_ref())
            .build()
    }

    /// Restores saved file paths as lazy `Unloaded` tabs (loading the first tab immediately).
    fn restore_saved_paths(&mut self) {
        let Some(raw) = recollections::recall(FILES_RECOLLECTION_KEY) else {
            return;
        };
        for line in raw.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let path = PathBuf::from(line);
            if path.exists() && !self.pages.iter().any(|p| p.file_path() == path) {
                let tab_title = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Paint Range")
                    .to_string();
                self.pages.push(RangePageSlot::Unloaded {
                    file_path: path,
                    tab_title,
                });
            }
        }
        if !self.pages.is_empty() {
            let _ = self.ensure_page_loaded(0);
        }
    }

    fn persist_saved_paths(&self) {
        let joined = self
            .pages
            .iter()
            .map(|p| p.file_path().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        recollections::remember(FILES_RECOLLECTION_KEY, &joined);
    }

    pub fn last_loaded_file(&self) -> Option<PathBuf> {
        recollections::recall(LAST_FILE_RECOLLECTION_KEY).map(PathBuf::from)
    }

    /// Selects tab `index` and lazily loads its `PaintRange` from disk if not yet loaded.
    pub fn select_tab(&mut self, index: usize) {
        if index < self.pages.len() {
            self.active_tab = index;
            if let Err(err) = self.ensure_page_loaded(index) {
                self.status_message = format!("Failed to load tab: {err}");
            }
        }
    }

    pub fn ensure_page_loaded(&mut self, index: usize) -> epaint::Result<()> {
        let Some(slot) = self.pages.get(index) else {
            return Ok(());
        };
        if matches!(slot, RangePageSlot::Loaded(_)) {
            return Ok(());
        }
        let path = slot.file_path().to_path_buf();
        let mut file = File::open(&path)?;
        let paint_range = PaintRange::read(&mut file)?;
        let page = self.build_page(paint_range, path);
        self.pages[index] = RangePageSlot::Loaded(page);
        Ok(())
    }

    pub fn add_range_from_file(&mut self, path: &Path) -> epaint::Result<()> {
        let abs_path = absolute_path_buf(path).unwrap_or_else(|_| path.to_path_buf());
        if let Some(existing_idx) = self.pages.iter().position(|p| p.file_path() == abs_path) {
            self.select_tab(existing_idx);
            self.status_message = format!("'{}' is already open", abs_path.display());
            return Ok(());
        }

        let mut file = File::open(&abs_path)?;
        let paint_range = PaintRange::read(&mut file)?;
        let range_id = paint_range.range_id().clone();
        if let Some(dup_idx) = self
            .pages
            .iter()
            .position(|p| p.as_loaded().is_some_and(|lp| lp.range_id() == &range_id))
        {
            self.select_tab(dup_idx);
            self.status_message = format!("Range '{range_id}' is already open");
            return Ok(());
        }
        let page = self.build_page(paint_range, abs_path.clone());
        let title = page.tab_title();
        let insert_idx = self
            .pages
            .binary_search_by(|slot| slot.tab_title().cmp(&title))
            .unwrap_or_else(|idx| idx);
        self.pages.insert(insert_idx, RangePageSlot::Loaded(page));
        self.active_tab = insert_idx;
        recollections::remember(LAST_FILE_RECOLLECTION_KEY, &abs_path.to_string_lossy());
        self.persist_saved_paths();
        self.status_message = format!("Loaded '{title}'");
        Ok(())
    }
    pub fn remove_page(&mut self, index: usize) {
        if index < self.pages.len() {
            self.pages.remove(index);
            if self.active_tab >= self.pages.len() && !self.pages.is_empty() {
                self.active_tab = self.pages.len() - 1;
            }
            if !self.pages.is_empty() {
                let _ = self.ensure_page_loaded(self.active_tab);
            }
            self.persist_saved_paths();
        }
    }

    pub fn set_target_colour(&mut self, colour: Option<&impl Colour>) {
        self.target_colour = colour.map(|c| c.into_hcv());
        self.has_target = self.target_colour.is_some();
        let target_ref = self.target_colour.as_ref();
        for slot in &mut self.pages {
            if let Some(page) = slot.as_loaded_mut() {
                page.set_target_colour(target_ref);
            }
        }
    }
    pub fn active_page(&self) -> Option<&LoadedRangePage<M>> {
        self.pages.get(self.active_tab)?.as_loaded()
    }

    pub fn active_page_mut(&mut self) -> Option<&mut LoadedRangePage<M>> {
        self.pages.get_mut(self.active_tab)?.as_loaded_mut()
    }

    pub fn active_range_paint(&self, paint_key: &str) -> Option<RangePaint<M>> {
        self.active_page()?.paint_range.get_range_paint(paint_key)
    }

    pub fn handle_item_op(&self, op: RangeItemOp, key: &str) -> RangeManagerAction<M> {
        match op {
            RangeItemOp::AddToPalette => match self.active_range_paint(key) {
                Some(rp) => RangeManagerAction::AddToPalette(rp),
                None => RangeManagerAction::None,
            },
        }
    }

    pub fn primary_action_for(&self, paint_key: &str) -> RangeManagerAction<M> {
        match self.active_range_paint(paint_key) {
            Some(rp) => RangeManagerAction::AddToPalette(rp),
            None => RangeManagerAction::None,
        }
    }

    pub fn apply_toolbar_op(&self, op: RangeToolbarOp) -> RangeManagerAction<M> {
        match op {
            RangeToolbarOp::LoadRange => RangeManagerAction::LoadRangeRequested,
        }
    }
}

impl<M: PaintMedium> RangePaintFinder<M> for PaintRangeManager<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    fn find_range_paint(
        &self,
        paint_key: &str,
        series_id: Option<&PaintRangeId>,
    ) -> epaint::Result<RangePaint<M>> {
        for slot in &self.pages {
            if let Some(page) = slot.as_loaded() {
                if let Some(sid) = series_id
                    && page.range_id() != sid
                {
                    continue;
                }
                if let Some(rp) = page.paint_range.get_range_paint(paint_key) {
                    return Ok(rp);
                }
            } else if let Ok(mut file) = File::open(slot.file_path())
                && let Ok(range) = PaintRange::read(&mut file)
            {
                if let Some(sid) = series_id
                    && range.range_id() != sid
                {
                    continue;
                }
                if let Some(rp) = range.get_range_paint(paint_key) {
                    return Ok(rp);
                }
            }
        }
        if let Some(sid) = series_id {
            Err(epaint::Error::UnknownPaint(
                sid.clone(),
                paint_key.to_string(),
            ))
        } else {
            Err(epaint::Error::NotFound(paint_key.to_string()))
        }
    }
}
#[derive(Debug, Default)]
pub struct PaintRangeManagerBuilder<M: PaintMedium> {
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    phantom_data: PhantomData<M>,
}

impl<M: PaintMedium> PaintRangeManagerBuilder<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn table_width(&mut self, table_width: UFDRNum) -> &mut Self {
        self.table_width = Some(table_width);
        self
    }
    pub fn table_attr_types(&mut self, table_attr_types: &[ColourAttributeType]) -> &mut Self {
        self.table_attr_types = Some(table_attr_types.to_vec());
        self
    }
    pub fn wheel_attr_types(&mut self, wheel_attr_types: &[ScalarAttributeType]) -> &mut Self {
        self.wheel_attr_types = Some(wheel_attr_types.to_vec());
        self
    }

    pub fn build(&self) -> PaintRangeManager<M> {
        let toolbar = ButtonBar::new().icon_size(18).item(
            ButtonItem::builder(RangeToolbarOp::LoadRange)
                .label("Load Paint Range...")
                .icon_name("series_paint_load")
                .tooltip("Load a paint range file")
                .build(),
        );

        let mut manager = PaintRangeManager {
            pages: Vec::new(),
            active_tab: 0,
            target_colour: None,
            has_target: false,
            table_width: self.table_width,
            table_attr_types: self.table_attr_types.clone(),
            wheel_attr_types: self.wheel_attr_types.clone(),
            status_message: String::new(),
            toolbar,
        };
        manager.restore_saved_paths();
        manager
    }
}
