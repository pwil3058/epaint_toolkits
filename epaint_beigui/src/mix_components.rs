// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::new_mixing::WeightedAverageMixer;
use gcd::Gcd;

pub use colour_math::RGB;

pub use epaint::{PaintMedium, new_paint::RangePaint};

#[derive(Debug, Hash)]
pub struct MixComponent<M: PaintMedium> {
    pub range_paint: RangePaint<M>,
    pub parts: u64,
}

impl<M: PaintMedium> MixComponent<M> {
    pub fn new(range_paint: RangePaint<M>) -> Self {
        Self {
            range_paint,
            parts: 0,
        }
    }

    pub fn set_parts(&mut self, parts: u64) {
        self.parts = parts
    }

    pub fn divide_parts_by(&mut self, divisor: u64) {
        self.parts /= divisor;
    }

    pub fn rgb_parts(&self) -> (RGB<u8>, u64) {
        (self.range_paint.colour(), self.parts)
    }

    pub fn paint_parts(&self) -> (&RangePaint<M>, u64) {
        (&self.range_paint, self.parts)
    }
}

#[derive(Debug, Default, Hash)]
pub struct MixComponents<M: PaintMedium> {
    pub mix_components: Vec<MixComponent<M>>,
}

impl<M: PaintMedium> MixComponents<M> {
    pub fn non_zero_component_count(&self) -> usize {
        self.mix_components
            .iter()
            .fold(0, |count, mc| if mc.parts > 0 { count + 1 } else { count })
    }

    pub fn total_parts(&self) -> u64 {
        self.mix_components
            .iter()
            .fold(0, |total, mc| total + mc.parts)
    }

    pub fn rgb_contributions(&self) -> impl Iterator<Item = (RGB<u8>, u64)> {
        self.mix_components.iter().map(|c| c.rgb_parts())
    }

    pub fn paint_contributions(&self) -> impl Iterator<Item = (&RangePaint<M>, u64)> {
        self.mix_components.iter().map(|c| c.paint_parts())
    }

    fn binary_search_paint(&self, range_paint: &RangePaint<M>) -> Result<usize, usize> {
        self.mix_components
            .binary_search_by_key(&range_paint, |c| &c.range_paint)
    }

    pub fn add_paint(&mut self, range_paint: &RangePaint<M>) {
        if let Err(index) = self.binary_search_paint(range_paint) {
            let mix_component = MixComponent::<M>::new(range_paint.clone());
            self.mix_components.insert(index, mix_component);
        }
    }

    pub fn remove_paint(&mut self, range_paint: &RangePaint<M>) -> bool {
        if let Ok(index) = self.binary_search_paint(range_paint) {
            let mix_component = self.mix_components.remove(index);
            mix_component.parts > 0
        } else {
            false
        }
    }

    pub fn current_colour(&self) -> Option<RGB<u8>> {
        let mut mixer = WeightedAverageMixer::new();
        for (rgb, parts) in self.rgb_contributions() {
            if parts > 0 {
                mixer.add(&rgb, parts)
            }
        }
        mixer.mixed_colour()
    }

    pub fn zero_all_parts(&mut self) {
        for mix_component in self.mix_components.iter_mut() {
            mix_component.set_parts(0)
        }
    }

    pub fn parts_gcd(&self) -> u64 {
        self.mix_components
            .iter()
            .fold(0, |gcd, s| gcd.gcd(s.parts))
    }

    fn div_all_parts_by(&mut self, divisor: u64) {
        if divisor > 0 {
            for mix_component in self.mix_components.iter_mut() {
                mix_component.divide_parts_by(divisor);
            }
        }
    }

    pub fn normalize_parts(&mut self) {
        let gcd = self.parts_gcd();
        self.div_all_parts_by(gcd);
    }
}
