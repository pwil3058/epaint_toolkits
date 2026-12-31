// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::io::{Read, Write};
use std::ops::Deref;
use std::str::FromStr;

use crypto_hash::{Algorithm, Hasher};
use serde::{Deserialize, Serialize};

use crate::PaintRangeId;
use crate::paint::{Paint, RangePaint};
use crate::paint_medium::PaintMedium;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct PaintList<M: PaintMedium>(pub Vec<Paint<M>>);

impl<M: PaintMedium> Deref for PaintList<M> {
    type Target = Vec<Paint<M>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<M: PaintMedium> PaintList<M> {
    pub fn add(&mut self, paint: Paint<M>) -> Option<Paint<M>> {
        debug_assert!(self.is_sorted_unique());
        match self.0.binary_search_by_key(&paint.key(), |p| p.key()) {
            Ok(index) => {
                self.0.push(paint);
                let old = self.0.swap_remove(index);
                debug_assert!(self.is_sorted_unique());
                Some(old)
            }
            Err(index) => {
                self.0.insert(index, paint);
                None
            }
        }
    }

    pub fn remove(&mut self, key: &str) -> crate::Result<Paint<M>> {
        debug_assert!(self.is_sorted_unique());
        match self.0.binary_search_by_key(&key, |p| p.key()) {
            Ok(index) => Ok(self.0.remove(index)),
            Err(_) => Err(crate::Error::NotFound(key.to_string())),
        }
    }

    pub fn remove_all(&mut self) {
        self.0.clear();
    }

    pub fn is_sorted_unique(&self) -> bool {
        self.0.windows(2).all(|pair| pair[0].key() <= pair[1].key())
    }

    pub fn get_paint(&self, key: &str) -> Option<&Paint<M>> {
        let index = self.0.binary_search_by_key(&key, |p| p.key()).ok()?;
        self.0.get(index)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct PaintRange<M: PaintMedium> {
    pub range_id: PaintRangeId,
    pub paint_list: PaintList<M>,
}

impl<M: PaintMedium> PaintRange<M> {
    pub fn new(range_id: &PaintRangeId) -> Self {
        Self {
            range_id: range_id.clone(),
            paint_list: PaintList::default(),
        }
    }

    pub fn range_id(&self) -> &PaintRangeId {
        &self.range_id
    }

    pub fn set_proprietor(&mut self, proprietor: &str) {
        self.range_id.proprietor = proprietor.to_string();
    }

    pub fn set_range_name(&mut self, name: &str) {
        self.range_id.range_name = name.to_string();
    }

    pub fn add(&mut self, paint: Paint<M>) -> Option<Paint<M>> {
        self.paint_list.add(paint)
    }

    pub fn remove(&mut self, key: &str) -> crate::Result<Paint<M>> {
        self.paint_list.remove(key)
    }

    pub fn remove_all(&mut self) {
        self.paint_list.remove_all();
    }

    pub fn paints(&self) -> impl Iterator<Item = &Paint<M>> {
        self.paint_list.iter()
    }

    pub fn range_paints(&self) -> impl Iterator<Item = RangePaint<M>> {
        self.paint_list
            .iter()
            .map(|paint| RangePaint::from((paint, &self.range_id)))
    }

    pub fn is_sorted_unique(&self) -> bool {
        self.paint_list.is_sorted_unique()
    }

    pub fn get_paint(&self, key: &str) -> Option<&Paint<M>> {
        self.paint_list.get_paint(key)
    }

    pub fn get_range_paint(&self, key: &str) -> Option<RangePaint<M>> {
        debug_assert!(self.is_sorted_unique());
        if let Some(paint) = self.get_paint(key) {
            Some(RangePaint::from((paint, &self.range_id)))
        } else {
            let split = key.split("::").collect::<Vec<_>>();
            debug_assert!(split.len() == 2);
            let range_id = PaintRangeId::from_str(split[1]).expect("Programmer error");
            if range_id == self.range_id {
                let paint = self.get_paint(split[0])?;
                Some(RangePaint::from((paint, &self.range_id)))
            } else {
                None
            }
        }
    }

    pub fn read<R: Read>(reader: &mut R) -> crate::Result<Self>
    where
        Self: serde::de::DeserializeOwned,
    {
        let mut string = String::new();
        reader.read_to_string(&mut string)?;
        let series: Self = serde_json::from_str(&string)?;
        Ok(series)
    }

    pub fn write<W: Write>(&self, writer: &mut W) -> crate::Result<Vec<u8>> {
        let mut hasher = Hasher::new(Algorithm::SHA256);
        let json_text = serde_json::to_string_pretty(self)?;
        hasher.write_all(json_text.as_bytes())?;
        let digest = hasher.finish();
        writer.write_all(json_text.as_bytes())?;
        Ok(digest)
    }

    pub fn digest(&self) -> crate::Result<Vec<u8>> {
        let mut hasher = Hasher::new(Algorithm::SHA256);
        let json_text = serde_json::to_string_pretty(self)?;
        hasher.write_all(json_text.as_bytes())?;
        Ok(hasher.finish())
    }
}

pub trait RangePaintFinder<M: PaintMedium> {
    fn find_range_paint(
        &self,
        paint_key: &str,
        series_id: Option<&PaintRangeId>,
    ) -> Result<RangePaint<M>, crate::Error>;
}
