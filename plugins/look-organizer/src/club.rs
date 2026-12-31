use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use plugins::prelude::*;

/// What needs the club in a part of the look: its clothes, with how many colours each one has, and its colours.
#[derive(Debug, Default)]
struct Needs {
    clothes: BTreeMap<u32, (u32, bool)>,
    colors: BTreeSet<u32>,
}

/// What needs the club in each part. It never changes and its lists are long, so each one is asked for only once.
#[derive(Debug, Default)]
pub struct ClubNeeds(RefCell<BTreeMap<(String, bool), Needs>>);

impl ClubNeeds {
    /// Whether a garment, or a colour that is seen in it, is only for the club.
    pub fn has(&self, worn: &Garment, gender: Gender) -> bool {
        let mut known = self.0.borrow_mut();
        let needs = known.entry((worn.part.code().to_owned(), gender == Gender::Female)).or_default();
        if needs.clothes.is_empty() {
            needs.clothes = Looks.garments(worn.part, gender).iter().map(|choice| (choice.number, (choice.colors, choice.needs_club))).collect();
            needs.colors = Looks.colors(worn.part).iter().filter(|color| color.needs_club).map(|color| color.number).collect();
        }
        let Some((areas, needs_club)) = needs.clothes.get(&worn.number) else { return false };
        *needs_club || worn.colors.iter().take(*areas as usize).any(|color| needs.colors.contains(color))
    }
}

/// Whether the player has the club. While the client does not know it, they are not stopped.
pub fn is_member() -> bool {
    Me.about().is_none_or(|me| me.club != Club::None)
}
