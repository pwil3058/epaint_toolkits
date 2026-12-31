// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crypto_hash::{Algorithm, Hasher};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::str::FromStr;

use crate::PaintRangeId;
use crate::legacy_paint::{LegacyPaint, LegacyRangePaint};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct LegacyPaintRange {
    pub range_id: PaintRangeId,
    pub paint_list: Vec<LegacyPaint>,
}

impl LegacyPaintRange {
    pub fn new(range_id: &PaintRangeId) -> Self {
        Self {
            range_id: range_id.clone(),
            paint_list: Vec::new(),
        }
    }

    pub fn range_id(&self) -> &PaintRangeId {
        &self.range_id
    }

    pub fn set_proprietor(&mut self, proprietor: &str) {
        self.range_id.proprietor = proprietor.to_string()
    }

    pub fn set_range_name(&mut self, name: &str) {
        self.range_id.range_name = name.to_string()
    }

    pub fn add(&mut self, paint: LegacyPaint) -> Option<LegacyPaint> {
        debug_assert!(self.is_sorted_unique());
        match self
            .paint_list
            .binary_search_by_key(&paint.key(), |p| p.key())
        {
            Ok(index) => {
                self.paint_list.push(paint);
                let old = self.paint_list.swap_remove(index);
                debug_assert!(self.is_sorted_unique());
                Some(old)
            }
            Err(index) => {
                self.paint_list.insert(index, paint);
                None
            }
        }
    }

    pub fn remove(&mut self, key: &str) -> Result<LegacyPaint, crate::Error> {
        debug_assert!(self.is_sorted_unique());
        match self.paint_list.binary_search_by_key(&key, |p| p.key()) {
            Ok(index) => Ok(self.paint_list.remove(index)),
            Err(_) => Err(crate::Error::NotFound(key.to_string())),
        }
    }

    pub fn remove_all(&mut self) {
        self.paint_list.clear()
    }

    pub fn paints(&self) -> impl Iterator<Item = &LegacyPaint> {
        self.paint_list.iter()
    }

    pub fn range_paints(&self) -> impl Iterator<Item = LegacyRangePaint> {
        self.paint_list
            .iter()
            .map(|paint| LegacyRangePaint::from((paint, &self.range_id)))
    }

    pub fn is_sorted_unique(&self) -> bool {
        self.paint_list
            .windows(2)
            .all(|pair| pair[0].key() <= pair[1].key())
    }

    pub fn get_paint(&self, key: &str) -> Option<&LegacyPaint> {
        let index = self
            .paint_list
            .binary_search_by_key(&key, |p| p.key())
            .ok()?;
        self.paint_list.get(index)
    }

    pub fn get_range_paint(&self, key: &str) -> Option<LegacyRangePaint> {
        debug_assert!(self.is_sorted_unique());
        if let Some(paint) = self.get_paint(key) {
            Some(LegacyRangePaint::from((paint, &self.range_id)))
        } else {
            let split = key.split("::").collect::<Vec<_>>();
            debug_assert!(split.len() == 2);
            let range_id = PaintRangeId::from_str(split[1]).expect("Programmer error");
            if range_id == self.range_id {
                let paint = self.get_paint(split[0])?;
                Some(LegacyRangePaint::from((paint, &self.range_id)))
            } else {
                None
            }
        }
    }

    pub fn read<R: Read>(reader: &mut R) -> Result<Self, crate::Error> {
        let mut string = String::new();
        reader.read_to_string(&mut string)?;
        let series: Self = serde_json::from_str(&string)?;
        Ok(series)
    }

    pub fn write<W: Write>(&self, writer: &mut W) -> Result<Vec<u8>, crate::Error> {
        let mut hasher = Hasher::new(Algorithm::SHA256);
        let json_text = serde_json::to_string_pretty(self)?;
        hasher.write_all(json_text.as_bytes())?;
        let digest = hasher.finish();
        writer.write_all(json_text.as_bytes())?;
        Ok(digest)
    }

    pub fn digest(&self) -> Result<Vec<u8>, crate::Error> {
        let mut hasher = Hasher::new(Algorithm::SHA256);
        let json_text = serde_json::to_string_pretty(self)?;
        hasher.write_all(json_text.as_bytes())?;
        Ok(hasher.finish())
    }
}

pub trait LegacyRangePaintFinder {
    fn find_range_paint(
        &self,
        paint_key: &str,
        series_id: Option<&PaintRangeId>,
    ) -> Result<LegacyRangePaint, crate::Error>;
}

#[cfg(test)]
mod test {
    use colour_math::{HCV, HueConstants, IntoRGB};

    use crate::legacy_paint::LegacyPaint;
    use crate::legacy_paint_range::LegacyPaintRange;
    use crate::properties::{Properties, Property, PropertyType};

    #[test]
    fn save_and_recover() {
        let mut paint_series = LegacyPaintRange::default();
        paint_series.set_proprietor("owner");
        paint_series.set_range_name("range name");
        assert!(paint_series.range_paints().next().is_none());
        paint_series.add(LegacyPaint {
            #[cfg(feature = "paints_have_ids")]
            id: "red".to_string(),
            colour: HCV::RED.into_rgb(),
            name: "red".to_string(),
            notes: "whatever".to_string(),
            properties: Properties(vec![Property::from((PropertyType::Transparency, 1))]),
        });
        paint_series.add(LegacyPaint {
            #[cfg(feature = "paints_have_ids")]
            id: "yellow".to_string(),
            colour: HCV::YELLOW.into_rgb(),
            name: "yellow".to_string(),
            notes: "whatever".to_string(),
            properties: Properties(vec![Property::from((PropertyType::Transparency, 1))]),
        });
        let mut buffer: Vec<u8> = vec![];
        let _digest = paint_series.write(&mut buffer);
        let read_series = LegacyPaintRange::read(&mut &buffer[..]).unwrap();
        assert_eq!(paint_series.range_id(), read_series.range_id());
        assert_eq!(paint_series.paint_list.len(), read_series.paint_list.len());
        for (colln_paint1, colln_paint2) in
            paint_series.range_paints().zip(read_series.range_paints())
        {
            assert_eq!(colln_paint1, colln_paint2);
        }
    }
}
