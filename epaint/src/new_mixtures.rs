// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::io::{Read, Write};

use crypto_hash::{Algorithm, Hasher};
use gcd::Gcd;
use serde::{Deserialize, Serialize};

use colour_math::{Colour, IntoRGB};
use colour_math::{LightLevel, RGB, ScalarAttributeType, new_mixing::WeightedAverageMixer};

use colour_math_beigui::{ColouredShape, MakeColouredShape, Shape};

use colour_math_derive::Colour;

use crate::new_paint::RangePaint;
use crate::properties::Property;
use crate::{LabelText, MediumMixer, PaintMedium, TooltipText};

#[derive(Serialize, Deserialize, Colour, Clone, PartialEq, PartialOrd, Eq, Ord, Debug)]
pub struct Mixture<M: PaintMedium> {
    pub id: String,
    #[colour]
    pub colour: RGB<u8>,
    pub targeted_colour: Option<RGB<u8>>,
    pub name: String,
    pub notes: String,
    pub medium: M,
    pub components: Vec<(RangePaint<M>, u64)>,
}

impl<M: PaintMedium> Mixture<M> {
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
        self.medium.properties()
    }
}

impl<M: PaintMedium> Mixture<M> {
    pub fn builder(id: &str) -> MixtureBuilder<M> {
        MixtureBuilder::new(id)
    }

    pub fn targeted_rgb<L: LightLevel>(&self) -> Option<RGB<L>> {
        self.targeted_colour
            .as_ref()
            .map(|colour| colour.into_rgb::<L>())
    }

    pub fn targeted_colour(&self) -> Option<RGB<u8>> {
        self.targeted_colour
    }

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

    pub fn targeted_rgb_id(&self) -> String {
        format!("TARGET({})", self.name)
    }

    pub fn components(&self) -> impl Iterator<Item = &(RangePaint<M>, u64)> {
        self.components.iter()
    }
}

impl<M: PaintMedium> TooltipText for Mixture<M> {
    fn tooltip_text(&self) -> String {
        let mut string = self.label_text();
        if !self.notes.is_empty() {
            string.push('\n');
            string.push_str(&self.notes);
        };

        string
    }
}

impl<M: PaintMedium> LabelText for Mixture<M> {
    fn label_text(&self) -> String {
        format!("Mix {}: {}", self.id, self.name)
    }
}

impl<M: PaintMedium> MakeColouredShape for Mixture<M> {
    fn coloured_shape(&self) -> ColouredShape {
        let tooltip_text = self.tooltip_text();
        ColouredShape::new(&self.colour, &self.id, &tooltip_text, Shape::Diamond)
    }
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct MixingSession<M: PaintMedium> {
    pub notes: String,
    pub mixtures: Vec<Mixture<M>>,
}

impl<M: PaintMedium> MixingSession<M> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn set_notes(&mut self, notes: &str) {
        self.notes = notes.to_string()
    }

    pub fn mixtures(&self) -> impl Iterator<Item = &Mixture<M>> {
        self.mixtures.iter()
    }

    pub fn series_paints(&self) -> Vec<RangePaint<M>> {
        let mut v: Vec<RangePaint<M>> = vec![];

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

    pub fn add_mixture(&mut self, mixture: Mixture<M>) -> Option<Mixture<M>> {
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

    pub fn remove_mixture(&mut self, id: &str) -> Option<Mixture<M>> {
        debug_assert!(self.is_sorted_unique());
        let index = self.mixtures.binary_search_by_key(&id, |m| m.id()).ok()?;
        Some(self.mixtures.remove(index))
    }

    pub fn mixture(&self, id: &str) -> Option<&Mixture<M>> {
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

impl<M: PaintMedium> MixingSession<M> {
    pub fn read<R: Read>(reader: &mut R) -> Result<Self, crate::Error>
    where
        Self: serde::de::DeserializeOwned,
    {
        let mut string = String::new();
        reader.read_to_string(&mut string)?;
        let session: Self = serde_json::from_str(&string)?;
        Ok(session)
    }
}

impl<M: PaintMedium> MixingSession<M> {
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
pub struct MixtureBuilder<M: PaintMedium> {
    id: String,
    name: String,
    notes: String,
    series_components: Vec<(RangePaint<M>, u64)>,
    targeted_colour: Option<RGB<u8>>,
}

impl<M: PaintMedium> MixtureBuilder<M> {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            name: String::new(),
            notes: String::new(),
            series_components: vec![],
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

    pub fn targeted_colour(&mut self, colour: Option<&impl Colour>) -> &mut Self {
        self.targeted_colour = colour.map(|c| c.into_rgb());
        self
    }

    pub fn paint_components(&mut self, components: Vec<(RangePaint<M>, u64)>) -> &mut Self {
        self.series_components = components;
        self
    }

    pub fn paint_component(&mut self, component: (RangePaint<M>, u64)) -> &mut Self {
        self.series_components.push(component);
        self
    }

    pub fn build(&self) -> Option<Mixture<M>> {
        let non_zero: Vec<&(RangePaint<M>, u64)> = self
            .series_components
            .iter()
            .filter(|(_, parts)| *parts > 0)
            .collect();
        if non_zero.is_empty() {
            return None;
        }

        let mut gcd: u64 = 0;
        for (_, parts) in &non_zero {
            gcd = gcd.gcd(*parts);
        }

        let mut components = Vec::with_capacity(non_zero.len());
        let mut colour_mix = WeightedAverageMixer::new();
        let mut medium_mixer = MediumMixer::<M>::new();
        for (colln_paint, parts) in non_zero {
            let adjusted_parts = *parts / gcd;
            colour_mix.add(&colln_paint.colour().into_rgb::<u8>(), adjusted_parts);
            medium_mixer.add(&colln_paint.paint.medium, adjusted_parts);
            components.push((colln_paint.clone(), adjusted_parts));
        }

        Some(Mixture {
            id: self.id.clone(),
            colour: colour_mix.mixed_colour()?,
            targeted_colour: self.targeted_colour,
            name: self.name.clone(),
            notes: self.notes.clone(),
            medium: medium_mixer.mixed_medium(),
            components,
        })
    }
}

#[cfg(test)]
mod test {
    use colour_math::{HueConstants, RGB};

    use crate::new_mixtures::{MixingSession, MixtureBuilder};
    use crate::new_paint::Paint;
    use crate::new_paint_range::PaintRange;
    use crate::paint_medium::{AllPropertiesMedium, PaintMedium};
    use crate::properties::{Property, PropertyType};

    #[test]
    fn test_read_write_mixing_session() {
        let mut paint_series = PaintRange::<AllPropertiesMedium>::default();
        paint_series.set_proprietor("owner");
        paint_series.set_range_name("range name");
        assert!(paint_series.paints().next().is_none());

        let mut red_medium = AllPropertiesMedium::default();
        if let Some(p) = red_medium
            .properties_mut()
            .find(|p| p.property_type() == PropertyType::Transparency)
        {
            *p = Property::from((PropertyType::Transparency, 1));
        }

        let mut yellow_medium = AllPropertiesMedium::default();
        if let Some(p) = yellow_medium
            .properties_mut()
            .find(|p| p.property_type() == PropertyType::Transparency)
        {
            *p = Property::from((PropertyType::Transparency, 2));
        }

        paint_series.add(Paint {
            id: "red".to_string(),
            colour: RGB::<u8>::RED,
            name: "red".to_string(),
            notes: "whatever".to_string(),
            medium: red_medium,
        });
        paint_series.add(Paint {
            id: "yellow".to_string(),
            colour: RGB::<u8>::YELLOW,
            name: "yellow".to_string(),
            notes: "whatever".to_string(),
            medium: yellow_medium,
        });

        let mut session = MixingSession::<AllPropertiesMedium>::new();
        session.set_notes("a test mixing session");
        let yellow = paint_series.get_range_paint("yellow").unwrap();
        let red = paint_series.get_range_paint("red").unwrap();

        let mixture = MixtureBuilder::new("Mix:001")
            .paint_components(vec![(red.clone(), 1), (yellow.clone(), 1)])
            .name("orange")
            .build()
            .unwrap();
        assert_eq!(mixture.colour, RGB::<u8>::RED_YELLOW);
        session.add_mixture(mixture);

        let mixture = MixtureBuilder::new("Mix:002")
            .paint_component((yellow.clone(), 1))
            .paint_component((red.clone(), 2))
            .name("reddish_orange")
            .build()
            .unwrap();
        session.add_mixture(mixture);

        let mut buffer: Vec<u8> = vec![];
        let digest = session.write(&mut buffer).unwrap();
        let read_session = MixingSession::<AllPropertiesMedium>::read(&mut &buffer[..]).unwrap();
        assert_eq!(digest, read_session.digest().unwrap());
        assert_eq!(session.notes(), read_session.notes());
        assert_eq!(session.mixtures.len(), read_session.mixtures.len());
        for (mix1, mix2) in session.mixtures().zip(read_session.mixtures()) {
            assert_eq!(mix1.name, mix2.name);
        }
    }
}
