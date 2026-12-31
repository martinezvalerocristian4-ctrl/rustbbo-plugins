use std::collections::BTreeMap;

use plugins::prelude::*;

const HATS: &str = include_str!("../data/hats.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Nft,
    Rare,
    Limited,
    Redeemed,
    Club,
    Normal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    /// The favourites that go together before the others.
    Favourite,
    Nft,
    Rare,
    Redeemed,
    Club,
    Normal,
    /// What the player does not have, of any kind.
    Missing,
}

impl Kind {
    pub fn group(self) -> Group {
        match self {
            Kind::Nft => Group::Nft,
            Kind::Rare | Kind::Limited => Group::Rare,
            Kind::Redeemed => Group::Redeemed,
            Kind::Club => Group::Club,
            Kind::Normal => Group::Normal,
        }
    }

    pub fn reads(self) -> &'static str {
        match self {
            Kind::Nft => "NFT",
            Kind::Rare => "Rare",
            Kind::Limited => "LTD",
            Kind::Redeemed => "Claimed one",
            Kind::Club => "HC",
            Kind::Normal => "Ordinary",
        }
    }
}

impl Group {
    pub fn title(self) -> &'static str {
        match self {
            Group::Favourite => "Starred",
            Group::Nft => "NFT",
            Group::Rare => "Rares and LTD",
            Group::Redeemed => "Claimed",
            Group::Club => "HC",
            Group::Normal => "Normal",
            Group::Missing => "You do not have them",
        }
    }

    pub fn color(self) -> Color {
        Color::of(match self {
            Group::Favourite => 0xE0A800,
            Group::Missing => 0xFFFFFF,
            Group::Nft => 0xF47A12,
            Group::Rare => 0xD93A2F,
            Group::Redeemed => 0xF0B429,
            Group::Club => 0xD8B400,
            Group::Normal => 0x9A9A92,
        })
    }
}

/// The kind of each garment that is sold and the code of its furni, by its number.
#[derive(Debug, Default)]
pub struct Catalog(BTreeMap<u32, (Option<Kind>, String)>);

/// A list with fewer clothes did not come whole.
const FEWEST: usize = 1500;

impl Catalog {
    pub fn load() -> Self {
        Self(HATS.lines().filter_map(entry).collect())
    }

    /// Adds a newer list, which wins over what is here. It says whether it was a good one.
    pub fn renew(&mut self, list: &str) -> bool {
        let newer: BTreeMap<_, _> = list.lines().filter_map(entry).collect();
        let is_good = newer.len() >= FEWEST;
        if is_good {
            self.0.extend(newer);
        }
        is_good
    }

    pub fn kind(&self, choice: &GarmentChoice) -> Kind {
        match (choice.is_sold, choice.needs_club) {
            (true, _) => self.0.get(&choice.number).and_then(|(kind, _)| *kind).unwrap_or(Kind::Redeemed),
            (false, true) => Kind::Club,
            (false, false) => Kind::Normal,
        }
    }

    /// The name it has in the hotel. Only the clothes that come from a furni have one.
    pub fn name(&self, number: u32) -> Option<String> {
        let class = self.code(number).and_then(FurniClass::named)?;
        (!class.name.starts_with(&class.code)).then_some(class.name)
    }

    pub fn code(&self, number: u32) -> Option<&str> {
        self.0.get(&number).map(|(_, code)| code.as_str())
    }
}

fn entry(line: &str) -> Option<(u32, (Option<Kind>, String))> {
    let mut words = line.split(' ');
    let (number, letter, code) = (words.next()?.parse().ok()?, words.next()?, words.next()?);
    let kind = match letter {
        "n" => Some(Kind::Nft),
        "r" => Some(Kind::Rare),
        "l" => Some(Kind::Limited),
        _ => None,
    };
    Some((number, (kind, code.to_owned())))
}
