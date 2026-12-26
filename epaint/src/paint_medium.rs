// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;

use serde::{Deserialize, Serialize};

use crate::properties::{Properties, PropertiesMixer, Property, PropertyType, PropertyTypes};

pub trait PaintMedium:
    Default + Serialize + Clone + PartialEq + Eq + PartialOrd + Ord + Hash + Debug
{
    const NAME: &'static str;
    const PROPERTY_TYPES: &'static [PropertyType];

    fn properties(&self) -> impl Iterator<Item = Property>;
    fn properties_mut(&mut self) -> impl Iterator<Item = &mut Property>;
    fn from_properties(properties: &Properties) -> Self;

    fn list_headers() -> impl Iterator<Item = &'static str> {
        Self::PROPERTY_TYPES.iter().map(|pt| pt.list_header())
    }

    fn abbrev_values(&self) -> impl Iterator<Item = &'static str> {
        self.properties().map(|p| p.abbrev_value())
    }

    fn full_values(&self) -> impl Iterator<Item = &'static str> {
        self.properties().map(|p| p.value())
    }

    fn cmp_property(&self, other: &Self, index: usize) -> Ordering {
        match self.properties().zip(other.properties()).nth(index) {
            Some((a, b)) => a.u64_value().cmp(&b.u64_value()),
            None => Ordering::Equal,
        }
    }

    fn to_properties(&self) -> Properties {
        Properties(self.properties().collect())
    }
}

#[derive(Debug, Default)]
pub struct MediumMixer<M: PaintMedium> {
    mixer: PropertiesMixer,
    _medium: PhantomData<M>,
}

impl<M: PaintMedium> MediumMixer<M> {
    pub fn new() -> Self {
        Self {
            mixer: PropertiesMixer::new(&PropertyTypes(M::PROPERTY_TYPES.to_vec())),
            _medium: PhantomData,
        }
    }

    pub fn add(&mut self, medium: &M, parts: u64) {
        self.mixer.add(&medium.to_properties(), parts);
    }

    pub fn mixed_medium(&self) -> M {
        if self.mixer.total_parts == 0 {
            M::default()
        } else {
            M::from_properties(&self.mixer.mixed_properties())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Hash)]
pub struct AllPropertiesMedium(pub Properties);

impl Default for AllPropertiesMedium {
    fn default() -> Self {
        Self(Properties(
            Self::PROPERTY_TYPES
                .iter()
                .map(|t| t.default_property())
                .collect(),
        ))
    }
}

impl PaintMedium for AllPropertiesMedium {
    const NAME: &'static str = "All Properties Test";
    const PROPERTY_TYPES: &'static [PropertyType] = &[
        PropertyType::Transparency,
        PropertyType::Lightfastness,
        PropertyType::Permanence,
        PropertyType::Staining,
        PropertyType::Granulation,
        PropertyType::Opacity,
        PropertyType::Finish,
        PropertyType::Metallicness,
        PropertyType::Fluorescence,
        PropertyType::Luminescence,
    ];

    fn properties(&self) -> impl Iterator<Item = Property> {
        self.0.iter()
    }

    fn properties_mut(&mut self) -> impl Iterator<Item = &mut Property> {
        self.0.0.iter_mut()
    }

    fn from_properties(properties: &Properties) -> Self {
        Self(properties.clone())
    }
}
