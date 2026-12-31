use std::collections::BTreeMap;

use plugins::prelude::*;

/// The last colours of each part, by its code. A garment without colours says nothing of them, and the next one must have those of
/// before it.
pub type LastInks = BTreeMap<String, Vec<u32>>;

pub fn remember(last: &mut LastInks, look: &Look) {
    for garment in look.garments() {
        choose(last, garment.part, &garment.colors);
    }
}

/// These are now the first of the last colours of a part. The others stay.
pub fn choose(last: &mut LastInks, part: LookPart, colors: &[u32]) {
    let kept = last.entry(part.code().to_owned()).or_default();
    kept.resize(kept.len().max(colors.len()), 0);
    kept[..colors.len()].copy_from_slice(colors);
}

/// The colours for what the garment that is worn does not say: the last ones of its part, or the usual one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Inks {
    pub last: Vec<u32>,
    pub usual: u32,
}

impl Inks {
    pub fn get(&self, area: usize) -> u32 {
        self.last.get(area).copied().unwrap_or(self.usual)
    }
}
