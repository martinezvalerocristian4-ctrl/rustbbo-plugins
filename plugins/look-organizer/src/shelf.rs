use plugins::prelude::*;

use crate::inks::Inks;
use crate::bar;
use crate::catalog::{Group, Kind};
use crate::order::Hat;
use crate::standing;

pub const COLUMNS: usize = 6;
pub const SIDE: i32 = 50;
const PITCH: i32 = 54;
const WIDTH: i32 = 350;
pub const HEIGHT: i32 = 200;
pub const TITLE: i32 = 21;
const SHORTEST_THUMB: i32 = 30;
const WHEEL_STEP: i32 = 50;
/// How much is seen of what the player does not have.
const MISSING: u8 = 50;
const NOTHING: u32 = 0;
const STAR: u32 = 1_000_000;
const SCROLL: u32 = 2_000_000;
const UP: u32 = SCROLL + 1;
const DOWN: u32 = SCROLL + 2;

/// What the player did in the shelf.
#[derive(Debug, PartialEq, Eq)]
pub enum Wish {
    Wear(u32),
    TakeOff,
    Favourite(u32),
    Scroll(i32),
}

#[derive(Debug, Hash)]
enum Thing<'a> {
    Title(Group),
    TakeOff,
    Hat(&'a Hat),
}

#[derive(Debug)]
struct Placed<'a> {
    x: i32,
    y: i32,
    thing: Thing<'a>,
}

/// Every hat in its place, in a drawing that is taller than what is seen of it.
#[derive(Debug)]
pub struct Shelf<'a> {
    things: Vec<Placed<'a>>,
    height: i32,
    /// How much of it is seen at once.
    seen: i32,
}

impl<'a> Shelf<'a> {
    pub fn new(groups: &'a [(Group, Vec<Hat>)], has_titles: bool, can_take_off: bool) -> Self {
        let mut shelf = Self { things: Vec::new(), height: 0, seen: HEIGHT };
        let nothing = || can_take_off.then_some(Thing::TakeOff).into_iter();
        if has_titles && !groups.is_empty() {
            for (at, (group, hats)) in groups.iter().enumerate() {
                shelf.things.push(Placed { x: 0, y: shelf.height, thing: Thing::Title(*group) });
                shelf.height += TITLE;
                shelf.fill(nothing().filter(|_| at == 0).chain(hats.iter().map(Thing::Hat)));
            }
        } else {
            shelf.fill(nothing().chain(groups.iter().flat_map(|(_, hats)| hats).map(Thing::Hat)));
        }
        shelf
    }

    /// One for other things, which are drawn apart and are told by their number.
    pub fn plain(height: i32, seen: i32) -> Self {
        Self { things: Vec::new(), height, seen }
    }

    /// Whether something of so many lines is seen.
    pub fn sees(&self, y: i32, tall: i32) -> bool {
        y + tall > 0 && y < self.seen
    }

    fn fill(&mut self, things: impl Iterator<Item = Thing<'a>>) {
        let (top, before) = (self.height, self.things.len());
        self.things.extend(things.enumerate().map(|(at, thing)| Placed {
            x: (at % COLUMNS) as i32 * PITCH,
            y: top + (at / COLUMNS) as i32 * SIDE,
            thing,
        }));
        self.height += (self.things.len() - before).div_ceil(COLUMNS) as i32 * SIDE;
    }

    pub fn seen(self, seen: i32) -> Self {
        Self { seen, ..self }
    }

    fn track(&self) -> i32 {
        self.seen - 2 * bar::BUTTON
    }

    pub fn farthest(&self) -> i32 {
        (self.height - self.seen).max(0)
    }

    fn thumb(&self, scroll: i32) -> (i32, i32) {
        let size = (self.track() * self.seen / self.height.max(self.seen)).max(SHORTEST_THUMB);
        (scroll * (self.track() - size) / self.farthest().max(1), size)
    }

    pub fn draw(&self, draw: &mut Sketch, scroll: i32, part: LookPart, worn: Option<&Garment>, inks: &Inks) {
        let worn_key = worn.map(|worn| (worn.number, worn.colors.as_slice()));
        let seen: Vec<_> = self.things.iter().map(|placed| (placed.x, placed.y - scroll, &placed.thing)).collect();
        let seen: Vec<_> = seen.into_iter().filter(|(_, y, _)| self.sees(*y, SIDE)).collect();
        // Most of what the player does changes nothing here, and a garment costs more than anything else of the window.
        draw.layer((&seen, part, worn_key, inks, self.height, self.seen, scroll), |draw| self.draw_seen(draw, &seen, scroll, part, worn, inks));
    }

    fn draw_seen(&self, draw: &mut Sketch, seen: &[(i32, i32, &Thing)], scroll: i32, part: LookPart, worn: Option<&Garment>, inks: &Inks) {
        for (x, y, thing) in seen {
            let y = *y;
            match thing {
                Thing::Title(group) => draw_title(draw, *group, y),
                Thing::TakeOff => {
                    if worn.is_none() {
                        draw.client_image("avatar_editor_parts_hilite", (x + 2, y));
                    }
                    draw.rect((*x, y), (SIDE as u32, SIDE as u32)).opacity(0).id(NOTHING);
                    draw.client_image("avatar_editor_generic_remove_selection", (x + 13, y + 12));
                }
                Thing::Hat(hat) => draw_garment(draw, hat, (*x, y), part, worn, inks),
            }
        }
        self.draw_bar(draw, scroll);
    }

    pub fn draw_bar(&self, draw: &mut Sketch, scroll: i32) {
        if self.farthest() > 0 {
            bar::draw(draw, WIDTH - bar::WIDTH, self.seen, self.thumb(scroll), bar::Ids { thumb: SCROLL, up: UP, down: DOWN });
        }
    }

    pub fn wish(&self, touch: &CanvasTouch, scroll: i32, held: &mut i32) -> Option<Wish> {
        let to = |scroll: i32| Some(Wish::Scroll(scroll.clamp(0, self.farthest())));
        match (touch.gesture, touch.id) {
            (Gesture::Wheel(steps), _) => to(scroll - steps * WHEEL_STEP),
            (Gesture::Pressed | Gesture::Dragged, Some(SCROLL)) => {
                let (top, size) = self.thumb(scroll);
                if touch.gesture == Gesture::Pressed {
                    let from_top = touch.at.y - bar::BUTTON - top;
                    *held = if (0..size).contains(&from_top) { from_top } else { size / 2 };
                }
                to((touch.at.y - bar::BUTTON - *held) * self.farthest() / (self.track() - size).max(1))
            }
            (Gesture::Clicked, Some(SCROLL)) => None,
            (Gesture::Clicked, Some(UP)) => to(scroll - WHEEL_STEP),
            (Gesture::Clicked, Some(DOWN)) => to(scroll + WHEEL_STEP),
            (Gesture::Clicked, Some(NOTHING)) => Some(Wish::TakeOff),
            (Gesture::Clicked, Some(id)) if id >= STAR => Some(Wish::Favourite(id - STAR)),
            (Gesture::Clicked, Some(id)) => Some(Wish::Wear(id)),
            _ => None,
        }
    }
}

fn draw_title(draw: &mut Sketch, group: Group, y: i32) {
    draw.circle((6, y + 9), 4).color(group.color()).border(Color::of(0x555555));
    draw.text(Hotel.translate(group.title()), (14, y + 2)).bold();
    draw.line((0, y + TITLE - 2), (328, y + TITLE - 2)).color(Color::of(0xD3CFC3));
}

fn draw_garment(draw: &mut Sketch, hat: &Hat, (x, y): (i32, i32), part: LookPart, worn: Option<&Garment>, inks: &Inks) {
    let is_worn = worn.is_some_and(|worn| worn.number == hat.number);
    if is_worn {
        draw.client_image("avatar_editor_parts_hilite", (x + 2, y));
    }
    draw.rect((x, y), (SIDE as u32, SIDE as u32)).opacity(0).id(hat.number);
    let (alone, middle) = (alone(hat, part, worn, inks), (x + 3 + SIDE / 2, y + SIDE / 2));
    let opacity = if hat.is_mine { 100 } else { MISSING };
    if part == LookPart::Body {
        draw.head(&alone, middle).facing(Direction::East).opacity(opacity);
    } else {
        draw.avatar(&alone, middle).facing(standing::side_of(&alone)).opacity(opacity);
    }
    match hat.kind {
        Kind::Nft => _ = draw.image(image!("nft.png"), (x, y + 35)),
        Kind::Rare => _ = draw.image(image!("rare.png"), (x, y + 34)),
        Kind::Limited => _ = draw.image(image!("ltd.png"), (x, y + 34)),
        Kind::Redeemed => _ = draw.client_image("icons_wearable", (x, y + 34)),
        Kind::Club => _ = draw.client_image("icons_hc_icon_small", (x + 44, y + 40)),
        Kind::Normal => {}
    }
    let star = if hat.is_favourite { image!("star.png") } else { image!("star-off.png") };
    draw.image(star, (x, y)).id(STAR + hat.number);
}

/// A look that only has this garment, with the colours of the one that is worn.
fn alone(hat: &Hat, part: LookPart, worn: Option<&Garment>, inks: &Inks) -> Look {
    let mut look = Look::new("", Gender::Male);
    look.put_on(painted(part, hat.number, hat.areas, worn, inks));
    look
}

pub fn painted(part: LookPart, number: u32, areas: u32, worn: Option<&Garment>, inks: &Inks) -> Garment {
    let of_worn = |area: usize| worn.and_then(|worn| worn.colors.get(area)).copied().unwrap_or_else(|| inks.get(area));
    Garment { part, number, colors: (0..areas as usize).map(of_worn).collect() }
}
