// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::io::{Read, Write};

use crypto_hash::{Algorithm, Hasher};
use gcd::Gcd;
use serde::{Deserialize, Serialize};

#[cfg(feature = "targeted_mixtures")]
use colour_math::{Colour, IntoRGB};
use colour_math::{HCV, IntoHCV, LegacyWeightedAverageMixer, LightLevel, RGB, ScalarAttributeType};

use colour_math_beigui::{ColouredShape, MakeColouredShape, Shape};

use colour_math_derive::Colour;

use crate::legacy_paint::LegacyRangePaint;
use crate::properties::{Properties, PropertiesMixer, Property};
use crate::{LabelText, TooltipText};

#[derive(Serialize, Deserialize, Colour, Clone, PartialEq, PartialOrd, Eq, Ord, Debug)]
pub struct LegacyMixture {
    pub id: String,
    #[colour]
    pub colour: HCV,
    #[cfg(feature = "targeted_mixtures")]
    pub targeted_colour: Option<HCV>,
    pub name: String,
    pub notes: String,
    pub properties: Properties,
    pub components: Vec<(LegacyRangePaint, u64)>,
}

impl LegacyMixture {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn iter_properties(&self) -> impl Iterator<Item = Property> {
        self.properties.iter()
    }
}

impl LegacyMixture {
    #[cfg(feature = "targeted_mixtures")]
    pub fn targeted_rgb<L: LightLevel>(&self) -> Option<RGB<L>> {
        self.targeted_colour
            .as_ref()
            .map(|colour| colour.into_rgb::<L>())
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn targeted_colour(&self) -> Option<HCV> {
        self.targeted_colour
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn targeted_rgb_shape(&self) -> ColouredShape {
        let tooltip_text = format!("Target for: {}", self.tooltip_text());
        let id = self.targeted_rgb_id();
        ColouredShape::new(
            &self.targeted_colour.expect("programmer error"),
            &id,
            &tooltip_text,
            Shape::Circle,
        )
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn targeted_rgb_id(&self) -> String {
        format!("TARGET({})", self.name)
    }

    pub fn components(&self) -> impl Iterator<Item = &(LegacyRangePaint, u64)> {
        self.components.iter()
    }
}

impl TooltipText for LegacyMixture {
    fn tooltip_text(&self) -> String {
        let mut string = self.label_text();
        if !self.notes.is_empty() {
            string.push('\n');
            string.push_str(&self.notes);
        };

        string
    }
}

impl LabelText for LegacyMixture {
    fn label_text(&self) -> String {
        format!("Mix {}: {}", self.id, self.name)
    }
}

impl MakeColouredShape for LegacyMixture {
    fn coloured_shape(&self) -> ColouredShape {
        let tooltip_text = self.tooltip_text();
        ColouredShape::new(&self.colour, &self.id, &tooltip_text, Shape::Diamond)
    }
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct LegacyMixingSession {
    notes: String,
    mixtures: Vec<LegacyMixture>,
}

impl LegacyMixingSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn set_notes(&mut self, notes: &str) {
        self.notes = notes.to_string()
    }

    pub fn mixtures(&self) -> impl Iterator<Item = &LegacyMixture> {
        self.mixtures.iter()
    }

    pub fn series_paints(&self) -> Vec<LegacyRangePaint> {
        let mut v: Vec<LegacyRangePaint> = vec![];

        for mixture in self.mixtures.iter() {
            for (colln_paint, _parts) in mixture.components.iter() {
                match v.binary_search_by_key(&colln_paint.key(), |p| p.key()) {
                    Ok(_) => (),
                    Err(index) => v.insert(index, colln_paint.clone()),
                }
            }
        }

        v
    }

    pub fn add_mixture(&mut self, mixture: LegacyMixture) -> Option<LegacyMixture> {
        debug_assert!(self.is_sorted_unique());
        match self
            .mixtures
            .binary_search_by_key(&mixture.id(), |m| m.id())
        {
            Ok(index) => {
                self.mixtures.push(mixture);
                let old = self.mixtures.swap_remove(index);
                debug_assert!(self.is_sorted_unique());
                Some(old)
            }
            Err(index) => {
                self.mixtures.insert(index, mixture);
                None
            }
        }
    }

    pub fn mixture(&self, id: &str) -> Option<&LegacyMixture> {
        debug_assert!(self.is_sorted_unique());
        let index = self.mixtures.binary_search_by_key(&id, |p| p.id()).ok()?;
        self.mixtures.get(index)
    }

    pub fn is_sorted_unique(&self) -> bool {
        self.mixtures
            .windows(2)
            .all(|pair| pair[0].id <= pair[1].id)
    }
}

impl LegacyMixingSession {
    pub fn read<R: Read>(reader: &mut R) -> Result<Self, crate::Error> {
        let mut string = String::new();
        reader.read_to_string(&mut string)?;
        let session: Self = serde_json::from_str(&string)?;
        Ok(session)
    }
}

impl LegacyMixingSession {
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

#[derive(Debug)]
pub struct LegacyMixtureBuilder {
    id: String,
    name: String,
    notes: String,
    series_components: Vec<(LegacyRangePaint, u64)>,
    #[cfg(feature = "targeted_mixtures")]
    targeted_colour: Option<HCV>,
}

impl LegacyMixtureBuilder {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            name: String::new(),
            notes: String::new(),
            series_components: vec![],
            #[cfg(feature = "targeted_mixtures")]
            targeted_colour: None,
        }
    }

    pub fn id(&mut self, id: &str) -> &mut Self {
        self.id = id.to_string();
        self
    }

    pub fn name(&mut self, name: &str) -> &mut Self {
        self.name = name.to_string();
        self
    }

    pub fn notes(&mut self, notes: &str) -> &mut Self {
        self.notes = notes.to_string();
        self
    }

    #[cfg(feature = "targeted_mixtures")]
    pub fn targeted_colour(&mut self, colour: &impl Colour) -> &mut Self {
        self.targeted_colour = Some(colour.into_hcv());
        self
    }

    pub fn paint_components(&mut self, components: Vec<(LegacyRangePaint, u64)>) -> &mut Self {
        self.series_components = components;
        self
    }

    pub fn paint_component(&mut self, component: (LegacyRangePaint, u64)) -> &mut Self {
        self.series_components.push(component);
        self
    }

    pub fn build(&self) -> LegacyMixture {
        debug_assert!(!self.series_components.is_empty());
        let mut gcd: u64 = 0;
        for (_, parts) in self.series_components.iter() {
            debug_assert!(*parts > 0);
            gcd = gcd.gcd(*parts);
        }
        debug_assert!(gcd > 0);
        let mut components = vec![];
        let mut colour_mix = LegacyWeightedAverageMixer::new();
        let mut properties_mixer = PropertiesMixer::default();
        for (colln_paint, parts) in self.series_components.iter() {
            let adjusted_parts = *parts / gcd;
            colour_mix.add(&colln_paint.colour().into_hcv(), adjusted_parts);
            properties_mixer.add(&colln_paint.paint.properties, adjusted_parts);
            components.push((colln_paint.clone(), adjusted_parts));
        }
        LegacyMixture {
            id: self.id.to_string(),
            colour: colour_mix.mixed_colour().unwrap(),
            #[cfg(feature = "targeted_mixtures")]
            targeted_colour: self.targeted_colour,
            name: self.name.clone(),
            // series_id: self.series_id.clone(),
            notes: self.notes.clone(),
            properties: properties_mixer.mixed_properties(),
            components,
        }
    }
}

#[cfg(test)]
mod test {
    use colour_math::HueConstants;
    use colour_math::{HCV, RGB};

    use crate::legacy_paint::LegacyPaint;
    use crate::properties::{Properties, Property, PropertyType};

    use crate::legacy_mixtures::{LegacyMixingSession, LegacyMixtureBuilder};
    use crate::legacy_paint_range::LegacyPaintRange;

    #[test]
    fn test_read_write_paint_series() {
        let mut paint_series = LegacyPaintRange::default();
        paint_series.set_proprietor("owner");
        paint_series.set_range_name("range name");
        assert!(paint_series.range_paints().next().is_none());
        paint_series.add(LegacyPaint {
            #[cfg(feature = "paints_have_ids")]
            id: "red".to_string(),
            colour: RGB::<u8>::RED,
            name: "red".to_string(),
            notes: "whatever".to_string(),
            properties: Properties(vec![Property::from((PropertyType::Transparency, 1))]),
        });
        paint_series.add(LegacyPaint {
            #[cfg(feature = "paints_have_ids")]
            id: "yellow".to_string(),
            colour: RGB::<u8>::YELLOW,
            name: "yellow".to_string(),
            notes: "whatever".to_string(),
            properties: Properties(vec![Property::from((PropertyType::Transparency, 2))]),
        });
        let mut session: LegacyMixingSession = LegacyMixingSession::new();
        session.set_notes("a test mixing session");
        let yellow = paint_series.get_range_paint("yellow").unwrap();
        let red = paint_series.get_range_paint("red").unwrap();
        let mix = vec![(red.clone(), 1), (yellow.clone(), 1)];
        let mixture = LegacyMixtureBuilder::new("#001")
            .paint_components(mix)
            .name("orange")
            .build();
        assert_eq!(mixture.colour, HCV::RED_YELLOW);
        session.add_mixture(mixture);
        let mixture = LegacyMixtureBuilder::new("#002")
            .paint_component((yellow.clone(), 1))
            .paint_component((red.clone(), 2))
            .name("reddish_orange")
            .build();
        session.add_mixture(mixture);
        let mut buffer: Vec<u8> = vec![];
        let digest = session.write(&mut buffer).unwrap();
        let read_session = LegacyMixingSession::read(&mut &buffer[..]).unwrap();
        assert_eq!(digest, read_session.digest().unwrap());
        assert_eq!(session.notes(), read_session.notes());
        assert_eq!(session.mixtures.len(), read_session.mixtures.len());
        for (mix1, mix2) in session.mixtures().zip(read_session.mixtures()) {
            assert_eq!(mix1.name, mix2.name);
        }
    }
}
