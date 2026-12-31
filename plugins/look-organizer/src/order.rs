use plugins::prelude::*;

use crate::catalog::{Group, Kind};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Choice)]
pub enum First {
    #[default]
    Bought,
    Club,
    Normal,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Choice)]
pub enum Age {
    #[default]
    Newest,
    Oldest,
}

/// Where the favourites go.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Choice)]
pub enum Favourites {
    /// The bought ones before everything that is bought, and those of the club and the normal ones before the others like them.
    #[default]
    #[label("On top of mine")]
    Mine,
    #[label("On top of their category")]
    Category,
    #[label("On top of everything")]
    Everything,
}

impl Favourites {
    /// Whether the favourites of this group leave it to go together before the others.
    fn lifts(self, group: Group) -> bool {
        match self {
            Favourites::Mine => BOUGHT.contains(&group),
            Favourites::Category => false,
            Favourites::Everything => true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Filter {
    #[default]
    All,
    Favourites,
    Only(Group),
}

/// A garment of the shelf, of any part.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hat {
    pub number: u32,
    pub areas: u32,
    pub kind: Kind,
    pub is_favourite: bool,
    /// Whether the player has it. The others are only to try them on.
    pub is_mine: bool,
    /// How wide and how tall it is drawn.
    pub size: (i32, i32),
}

const BOUGHT: [Group; 3] = [Group::Nft, Group::Rare, Group::Redeemed];

impl First {
    fn groups(self) -> Vec<Group> {
        match self {
            First::Bought => [&BOUGHT[..], &[Group::Club, Group::Normal]].concat(),
            First::Club => [&[Group::Club, Group::Normal][..], &BOUGHT].concat(),
            First::Normal => [&[Group::Normal, Group::Club][..], &BOUGHT].concat(),
        }
    }
}

/// The clothes of each group that has any. The favourites that stay in their own group go before the others of it.
pub fn grouped(hats: &[Hat], filter: Filter, first: First, age: Age, favourites: Favourites) -> Vec<(Group, Vec<Hat>)> {
    let is_seen = |hat: &&Hat| match filter {
        Filter::All => true,
        Filter::Favourites => hat.is_favourite,
        Filter::Only(group) => hat.kind.group() == group,
    };
    let place = |hat: &Hat| match hat.kind.group() {
        _ if !hat.is_mine => Group::Missing,
        group if filter == Filter::All && hat.is_favourite && favourites.lifts(group) => Group::Favourite,
        group => group,
    };
    let order = first.groups();
    let of = |group: Group| {
        let mut found: Vec<Hat> = hats.iter().filter(is_seen).filter(|hat| place(hat) == group).cloned().collect();
        // The favourites that go together follow the order of the groups they leave.
        let turn = |hat: &Hat| order.iter().position(|one| group == Group::Favourite && *one == hat.kind.group());
        found.sort_by_key(|hat| (!hat.is_favourite, turn(hat), if age == Age::Newest { u32::MAX - hat.number } else { hat.number }));
        (group, found)
    };
    let mut groups = order.clone();
    let top = groups.iter().position(|group| favourites.lifts(*group)).unwrap_or_default();
    groups.insert(top, Group::Favourite);
    groups.push(Group::Missing);
    groups.into_iter().map(of).filter(|(_, found)| !found.is_empty()).collect()
}
