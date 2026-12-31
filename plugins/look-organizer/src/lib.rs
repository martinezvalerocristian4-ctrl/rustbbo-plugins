use std::collections::{BTreeMap, BTreeSet};

use plugins::prelude::*;
use plugins::ui::{CanvasPart, FieldPart};

mod bar;
mod board;
mod catalog;
mod changes;
mod club;
mod extras;
mod inks;
mod mouse;
mod names;
mod order;
mod palette;
mod parts;
mod shelf;
mod small;
mod standing;
#[cfg(test)]
mod tests;

use board::{AGES, COLUMNS, Click, FACE, FIGURE, FIRSTS, Menu, PLACES, PLACES_IN_COLUMN, Paper, draw_arrows, draw_band, draw_grip, draw_label, draw_menu, draw_reset, draw_save, draw_tip, draw_turn};
use catalog::{Catalog, Group, Kind};
use changes::Changes;
use club::ClubNeeds;
use order::{Age, Filter, First, Hat, grouped};
use palette::Palette;
use extras::{EXTRAS, Extra, Icon, Life, Span};
use inks::{Inks, LastInks};
use mouse::{Feel, Hand, Mouse, Place};
use parts::{HEAD, PAGES};
use shelf::{Shelf, Wish, painted};
use small::{Seen, Small, draw_small};

const FACINGS: [Direction; 8] = [
    Direction::South,
    Direction::SouthWest,
    Direction::West,
    Direction::NorthWest,
    Direction::North,
    Direction::NorthEast,
    Direction::East,
    Direction::SouthEast,
];
/// How much larger the avatar is seen.
const LARGE: u32 = 2;
/// Where the avatar stands in its canvas, and half of each line of its shadow.
const FEET: (i32, i32) = (32, 101);
/// The client only saves for a plugin in these places of the wardrobe. For the others the plugin tells it to the hotel.
const SAVED_PLACES: u32 = 10;
/// The first places of the wardrobe, which the club has. The others are of the VIP club.
const CLUB_PLACES: u32 = 5;
/// Where its feet are in the window, half of the height that the client gives to an avatar this large, and what it leaves between two things.
const FLOOR: i32 = 230;
const DRESSED: i32 = 105;
const GAP: i32 = 3;
/// Where the button that turns it is: the box of the avatar must end over it.
const TURNED: i32 = 258;
const SHADOW: [i32; 18] = [5, 9, 11, 13, 14, 15, 16, 16, 17, 17, 16, 16, 15, 14, 13, 11, 9, 5];
/// The first tabs are of clothes.
const CLOTHES: usize = PAGES.len();
const HATS: &str = "\u{A0}";
/// Its tabs have no words, and this one is told apart by a letter that is not seen.
const TABS: [(&str, Image); 8] = [
    ("", image!("tab-generic.png")),
    (HATS, image!("tab-head.png")),
    ("", image!("tab-torso.png")),
    ("", image!("tab-legs.png")),
    ("", image!("tab-misc.png")),
    ("", image!("tab-hotlooks.png")),
    ("", image!("tab-effects.png")),
    ("", image!("tab-nft.png")),
];

const ENTER_AGAIN: &str = "To see all your claimed clothes, leave Habbo and enter again. Only this once";

/// What is drawn in the window, which is a view of its own in each of its heights.
struct Board<'v> {
    me: &'v mut CanvasPart,
    paper: &'v mut CanvasPart,
    shelf: &'v mut CanvasPart,
    search: &'v mut FieldPart,
    colors: &'v mut CanvasPart,
    label: &'v mut CanvasPart,
    reset: &'v mut CanvasPart,
    menu: &'v mut CanvasPart,
    whole: &'v mut CanvasPart,
    tip: &'v mut CanvasPart,
    hint: &'v mut CanvasPart,
}

macro_rules! heights {
    ($($rows:pat => $name:ident $file:literal),*) => {
        $(#[view($file)]
        struct $name;)*

        fn view_board(ui: &mut Ui, rows: (i32, bool), fill: impl FnOnce(&mut Board)) {
            match rows {
                $($rows => ui.view(|$name { me, paper, shelf, search, colors, label, reset, menu, whole, tip, hint }: &mut $name| {
                    fill(&mut Board { me, paper, shelf, search, colors, label, reset, menu, whole, tip, hint });
                }),)*
            }
        }
    };
}

heights! {
    (1, false) => Board1 "board-1.html",
    (2, false) => Board2 "board-2.html",
    (3, false) => Board3 "board-3.html",
    (4, false) => Board4 "board-4.html",
    (_, false) => Board0 "board-0.html",
    (1, true) => FullBoard1 "board-1-full.html",
    (2, true) => FullBoard2 "board-2-full.html",
    (3, true) => FullBoard3 "board-3-full.html",
    (4, true) => FullBoard4 "board-4-full.html",
    (_, true) => FullBoard0 "board-0-full.html"
}

fn draw_place(draw: &mut Sketch, place: u32, seen: Option<&(&Look, Seen<'_>)>, hand: Hand) {
    let ground = match hand.on(FACE + place) {
        Feel::Still => 0xADADAD,
        Feel::Under => 0xE1E1E1,
        Feel::Down => 0x8A8A8A,
    };
    draw.rect((FIGURE, 0), (30, 46)).color(Color::of(ground)).round(4);
    let Some((look, seen)) = seen else { return };
    draw_small(draw, (FIGURE, 0), look, seen);
    draw.rect((FIGURE, 0), (30, 46)).opacity(0).id(FACE + place);
}

/// Why something that is tried on can't be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Lack {
    Garment,
    Club,
}

impl Lack {
    fn reads(self) -> &'static str {
        match self {
            Lack::Garment => "Some is not yours",
            Lack::Club => "You need HC",
        }
    }
}

#[plugin]
struct LookOrganizer {
    #[default(true)]
    replaces_editor: bool,
    #[default(true)]
    has_sections: bool,
    #[default(true)]
    has_filters: bool,
    shows_missing: bool,
    first: First,
    age: Age,
    favourites: BTreeSet<u32>,
    owned: Option<Vec<u32>>,
    /// How long each effect of the player lasts.
    spans: BTreeMap<u32, Span>,
    /// The last colours of each part of the look.
    last_inks: LastInks,
    #[skip]
    catalog: Catalog,
    #[skip]
    choices: Vec<GarmentChoice>,
    #[skip]
    colors: Vec<GarmentColor>,
    /// The clothes in their order, which only changes when the player does something.
    #[skip]
    sorted: Option<Vec<(Group, Vec<Hat>)>>,
    /// The words about the garment that is worn, and which one it is.
    #[skip]
    words: Option<(u32, (String, Kind))>,
    #[skip]
    wardrobe: [Option<Look>; PLACES],
    #[skip]
    small: Small,
    /// Whether the small pictures are still being made.
    #[skip]
    is_drawing: bool,
    #[skip]
    look: Look,
    #[skip]
    changes: Changes,
    /// The open tab when it is one of the last, which are not of clothes.
    #[skip]
    extra: Option<Extra>,
    /// The looks of the moment and the collectibles of the player, when they have come.
    #[skip]
    featured: Option<Vec<Look>>,
    #[skip]
    collectibles: Option<Vec<CollectibleLook>>,
    /// The collectible that is tried on. It is worn whole, so it is only that while nothing of it changes.
    #[skip]
    collectible: Option<CollectibleLook>,
    /// The effect to wear when saving, or none of them, once the player has chosen.
    #[skip]
    effect: Option<Option<u32>>,
    /// The last look tried on for the other gender.
    #[skip]
    other: Look,
    /// What the player has tried on without having it.
    #[skip]
    borrowed: BTreeSet<u32>,
    #[skip]
    club_needs: ClubNeeds,
    /// The rows that the window has over those of the original. It is not saved, so it always opens as low as that one.
    #[skip]
    rows: i32,
    #[skip]
    mouse: Mouse,
    #[skip]
    hides_wardrobe: bool,
    /// Which of the tabs is open, and what each one shows.
    #[skip]
    page: usize,
    #[skip]
    parts: Vec<LookPart>,
    #[skip]
    is_ready: bool,
    #[skip]
    filter: Filter,
    /// What the player looks for by its name, while the search is open.
    #[skip]
    search: Option<String>,
    /// The names of the clothes, ready to look for something in them.
    #[skip]
    names: BTreeMap<u32, String>,
    #[skip]
    menu: Option<Menu>,
    #[skip]
    scroll: i32,
    /// How far from the top of the bar the player holds it.
    #[skip]
    held: i32,
    #[skip]
    line_of_colors: i32,
    #[skip]
    facing: usize,
    #[skip]
    sight: Sight,
    #[skip]
    goes_to_hats: bool,
}

impl LookOrganizer {
    /// Takes the look of the player to change it. There is none outside of a room.
    fn begin(&mut self) -> bool {
        let Some(me) = Me.user() else { return false };
        self.look = me.look;
        inks::remember(&mut self.last_inks, &self.look);
        self.changes.clear();
        (self.extra, self.collectibles, self.collectible, self.effect) = (None, None, None, None);
        self.other = parts::usual_look(parts::other_gender(self.look.gender));
        self.catalog = Catalog::load();
        (self.page, self.parts) = (HEAD, parts::FIRSTS.to_vec());
        self.show_part();
        (self.facing, self.words, self.search) = (0, None, None);
        (self.is_ready, self.goes_to_hats) = (true, true);
        self.small.retry();
        Looks.ask_wardrobe();
        true
    }

    /// What can be chosen now, among the parts of the open tab.
    fn part(&self) -> LookPart {
        self.parts.get(self.page).copied().unwrap_or(LookPart::Hat)
    }

    /// Asks for the clothes and the colours of the chosen part. It is done only when it changes, because the lists are long.
    fn show_part(&mut self) {
        let part = self.part();
        self.choices = Looks.garments(part, self.look.gender);
        self.colors = Looks.colors(part);
        self.colors.sort_by_key(|color| color.needs_club);
        (self.scroll, self.line_of_colors) = (0, 0);
        (self.sorted, self.menu) = (None, None);
    }

    fn go_to_page(&mut self, page: usize) {
        if self.page != page || self.extra.take().is_some() {
            self.page = page;
            self.show_part();
        }
    }

    fn go_to_extra(&mut self, extra: Extra) {
        if self.extra == Some(extra) {
            return;
        }
        (self.extra, self.scroll, self.menu, self.search) = (Some(extra), 0, None, None);
        self.sorted = None;
        match extra {
            Extra::Looks if self.featured.is_none() => Looks.ask_featured(),
            Extra::Collectibles if self.collectibles.is_none() => Looks.ask_collectibles(),
            _ => {}
        }
    }

    /// The looks of the open tab. Those of the moment are only the ones for who is dressed here.
    fn looks(&self) -> Vec<&Look> {
        match self.extra {
            Some(Extra::Looks) => self.featured.iter().flatten().filter(|look| look.gender == self.look.gender).collect(),
            Some(Extra::Collectibles) => self.collectibles.iter().flatten().map(|own| &own.look).collect(),
            _ => Vec::new(),
        }
    }

    /// A little each time, because all at once is too much for a plugin.
    fn draw_pictures(&mut self) {
        Clock.after(Duration::from_millis(50), |plugin: &mut Self| {
            plugin.is_drawing = plugin.small.go_on();
            if plugin.is_drawing {
                plugin.draw_pictures();
            }
        });
    }

    /// Asks for the small pictures that are not here yet.
    fn ask_pictures(&mut self) {
        let collectibles = self.collectibles.iter().flatten().map(|own| &own.look).take(small::MOST_ASKED);
        self.small.ask(self.wardrobe.iter().flatten().chain(self.featured.iter().flatten()).chain(collectibles));
    }

    /// Tries on a whole look, which can have clothes that the player does not have.
    fn try_on(&mut self, look: Look) {
        self.choose_gender(look.gender);
        for worn in look.garments() {
            if Looks.garments(worn.part, look.gender).iter().any(|choice| choice.number == worn.number && choice.is_sold) {
                self.borrowed.insert(worn.number);
            }
        }
        self.look = look;
    }

    fn tried_collectible(&self) -> Option<&CollectibleLook> {
        self.collectible.as_ref().filter(|own| own.look == self.look)
    }

    /// The effect that is chosen here, or the one that the avatar has on.
    fn chosen_effect(&self, effects: &[OwnEffect]) -> Option<u32> {
        self.effect.unwrap_or_else(|| effects.iter().find(|own| own.is_on).map(|own| own.effect.number))
    }

    fn choose_part(&mut self, part: LookPart) {
        if let Some(chosen) = self.parts.get_mut(self.page) {
            *chosen = part;
            self.show_part();
        }
    }

    fn choose_gender(&mut self, gender: Gender) {
        if self.look.gender != gender {
            std::mem::swap(&mut self.look, &mut self.other);
            self.show_part();
        }
    }

    /// The colours for the clothes of the open tab when what is worn there has none.
    fn inks(&self) -> Inks {
        let last = self.last_inks.get(self.part().code()).cloned().unwrap_or_default();
        Inks { last, usual: self.colors.first().map_or(0, |color| color.number) }
    }

    /// The claimed clothes of the player. The hotel only tells them when somebody enters: until then, those that they wear and those of
    /// their wardrobe, which are theirs too.
    fn known_to_be_mine(&self) -> BTreeSet<u32> {
        if let Some(owned) = &self.owned {
            return owned.iter().copied().collect();
        }
        let worn = Me.user().map(|me| me.look);
        worn.iter().chain(self.wardrobe.iter().flatten()).flat_map(|look| look.garments()).map(|garment| garment.number).collect()
    }

    fn garments(&self) -> Vec<Hat> {
        let owned = self.known_to_be_mine();
        // Faces are drawn cut, all alike.
        let size = |number| if self.part() == LookPart::Body { (0, 0) } else { standing::size_of(number) };
        let hat = |choice: &GarmentChoice| Hat {
            number: choice.number,
            areas: choice.colors,
            kind: self.catalog.kind(choice),
            is_favourite: self.favourites.contains(&choice.number),
            is_mine: !choice.is_sold || owned.contains(&choice.number),
            size: size(choice.number),
        };
        self.choices.iter().map(hat).filter(|hat| hat.is_mine || self.shows_missing).collect()
    }

    /// Whether it was tried on without being of the player.
    fn is_missing(&self, number: u32) -> bool {
        self.borrowed.contains(&number) && !self.known_to_be_mine().contains(&number)
    }

    /// Why the hotel would not keep what the avatar wears here, if it is so.
    fn lack(&self) -> Option<Lack> {
        if self.tried_collectible().is_some() {
            return None;
        }
        let garments = self.look.garments();
        if garments.iter().any(|worn| self.is_missing(worn.number)) {
            return Some(Lack::Garment);
        }
        if club::is_member() {
            return None;
        }
        // What the player already wears outside of here is not a change of this window.
        let now = Me.user().map(|me| me.look);
        let is_worn = |worn: &Garment| now.as_ref().is_some_and(|now| now.garment(worn.part).as_ref() == Some(worn));
        garments.iter().any(|worn| !is_worn(worn) && self.club_needs.has(worn, self.look.gender)).then_some(Lack::Club)
    }

    fn can_save(&self) -> bool {
        self.lack().is_none()
    }

    /// Changes only what the player changed here of what they wear now, which may be another look since the window was opened.
    fn save(&self) {
        let Some(me) = Me.user().filter(|_| self.can_save()) else { return };
        let look = self.changes.over(&self.look, &me.look);
        if let Some(own) = self.tried_collectible() {
            Looks.wear_collectible(&own.id);
        } else if look != me.look {
            Me.wear(&look);
        }
        if let Some(effect) = self.effect {
            Me.use_effect(effect);
        }
    }

    /// Whether the hotel keeps what is saved in a place of the wardrobe, which is only for the club.
    fn has_place(place: u32) -> bool {
        match Me.about().map(|me| me.club).unwrap_or_default() {
            Club::Vip => true,
            Club::Club => place <= CLUB_PLACES,
            _ => false,
        }
    }

    fn shelf_of<'a>(&self, groups: &'a [(Group, Vec<Hat>)]) -> Shelf<'a> {
        let can_take_off = self.filter == Filter::All && !self.is_searching() && parts::can_take_off(self.part(), self.look.gender);
        Shelf::new(groups, self.has_sections, can_take_off)
    }

    /// Whether the window can be made taller, or lower again.
    /// How much higher the clothes start when nothing is seen over them: neither the bar of filters nor the box to search.
    fn lift(&self) -> i32 {
        if self.has_filters || self.search.is_some() { 0 } else { shelf::LIFT }
    }

    fn can_stretch(&self, shelf: &Shelf) -> bool {
        self.rows > 0 || shelf.farthest() > 0
    }

    fn extra(&self) -> i32 {
        self.rows * shelf::SIDE
    }

    /// Whether the player has written something to look for.
    fn is_searching(&self) -> bool {
        self.search.as_ref().is_some_and(|search| !search.trim().is_empty())
    }

    /// Puts the clothes in order when something of it has changed. A search looks among all of them, whatever the bar says.
    fn sort(&mut self) {
        if self.sorted.is_some() {
            return;
        }
        let mut garments = self.garments();
        let is_searching = self.is_searching();
        if is_searching {
            let wanted = names::plain(self.search.as_deref().unwrap_or_default().trim());
            let (names, catalog) = (&mut self.names, &self.catalog);
            garments.retain(|garment| {
                let name = names.entry(garment.number).or_insert_with(|| catalog.name(garment.number).map(|name| names::plain(&name)).unwrap_or_default());
                names::has(name, &wanted)
            });
        }
        let filter = if is_searching { Filter::All } else { self.filter };
        self.sorted = Some(grouped(&garments, filter, self.first, self.age));
    }

    fn draw_search(&mut self, board: &mut Board) {
        board.search.show(self.search.is_some());
        if let Some(search) = &mut self.search
            && board.search.input(search)
        {
            (self.scroll, self.sorted, self.menu) = (0, None, None);
        }
    }

    fn draw_shelf(&mut self, board: &mut Board) {
        let part = self.part();
        // A click in what is drawn before it can have changed what is seen.
        self.sort();
        let groups = self.sorted.take().unwrap_or_default();
        let shelf = self.shelf_of(&groups).seen(shelf::HEIGHT + self.lift() + self.extra());
        let (worn, inks) = (self.look.garment(part), self.inks());
        self.scroll = shelf.row_at(self.scroll);
        let hand = self.mouse.hand(Place::Shelf);
        let canvas = board.shelf.draw(|draw| shelf.draw(draw, self.scroll, part, worn.as_ref(), &inks, hand));
        let touch = canvas.follow_pointer().follow_wheel().touched();
        self.mouse.follow(Place::Shelf, touch.as_ref());
        if touch.as_ref().is_some_and(|touch| !matches!(touch.gesture, Gesture::Hovered | Gesture::Left)) {
            self.menu = None;
        }
        let wish = touch.and_then(|touch| shelf.wish(&touch, self.scroll, &mut self.held));
        if !matches!(wish, Some(Wish::Favourite(_))) {
            self.sorted = Some(groups);
        }
        match wish {
            Some(Wish::Scroll(to)) => self.scroll = to,
            Some(Wish::TakeOff) => self.look.take_off(part),
            Some(Wish::Wear(number)) => {
                let choice = self.choices.iter().find(|choice| choice.number == number);
                let areas = choice.map_or(0, |choice| choice.colors);
                if choice.is_some_and(|choice| choice.is_sold) {
                    self.borrowed.insert(number);
                }
                self.look.put_on(painted(part, number, areas, worn.as_ref(), &inks));
                self.line_of_colors = 0;
            }
            Some(Wish::Favourite(number)) => {
                if !self.favourites.remove(&number) {
                    self.favourites.insert(number);
                }
            }
            None => {}
        }
    }

    fn life(&self, own: &OwnEffect) -> Life {
        Life::of(own, self.spans.get(&own.effect.number))
    }

    /// One of the last tabs, in the place of the clothes. Only here can the avatar be seen with an effect on.
    fn draw_extra(&mut self, ui: &mut Ui, extra: Extra) {
        let effects = Me.effects();
        let chosen = self.chosen_effect(&effects);
        ui.column(|ui| {
            self.draw_extra_title(ui, extra, effects.is_empty());
            self.draw_extra_shelf(ui, extra, &effects, chosen);
            let top = shelf::HEIGHT + 75 + self.extra();
            let looks = self.looks().len();
            let shelf = if extra == Extra::Effects { extras::shelf_of_effects(effects.len(), shelf::HEIGHT) } else { extras::shelf_of_looks(looks, shelf::HEIGHT) };
            let can_stretch = self.can_stretch(&shelf);
            let draw_it = |draw: &mut Sketch| {
                if can_stretch {
                    draw_grip(draw, 0);
                }
            };
            let touch = ui.canvas(350, 100, |draw| draw.layer(can_stretch, draw_it)).touched();
            if let Some(rows) = touch.and_then(|touch| board::rows_of(&touch, top)) {
                self.rows = rows;
            }
        });
        ui.column(|ui| self.draw_dressed(ui, extra, &effects, chosen));
        let height = (board::HEIGHT + self.extra()) as u32;
        ui.canvas(1, height, |draw| draw.layer(height, |draw| {
            draw.rect((0, 0), (1, height)).color(Color::BLACK);
        }));
    }

    fn draw_extra_title(&mut self, ui: &mut Ui, extra: Extra, has_no_effects: bool) {
        let (is_here, is_empty) = match extra {
            Extra::Looks => (self.featured.is_some(), self.looks().is_empty()),
            Extra::Collectibles => (self.collectibles.is_some(), self.looks().is_empty()),
            Extra::Effects => (true, has_no_effects),
        };
        let nothing = is_empty.then(|| if is_here { extra.nothing() } else { "Loading…" });
        let hand = self.mouse.hand(Place::Title);
        let canvas = ui.canvas(350, 63, |draw| draw.layer((extra, nothing, hand), |draw| extras::draw_title(draw, extra, nothing, hand)));
        let touch = canvas.follow_pointer().touched();
        self.mouse.follow(Place::Title, touch.as_ref());
        if let Some(click) = touch.and_then(|touch| touch.clicked()).and_then(board::click) {
            self.follow(click);
        }
    }

    fn draw_extra_shelf(&mut self, ui: &mut Ui, extra: Extra, effects: &[OwnEffect], chosen: Option<u32>) {
        let (seen, hand) = (shelf::HEIGHT + self.extra(), self.mouse.hand(Place::Shelf));
        let count = self.looks().len();
        let shelf = if extra == Extra::Effects { extras::shelf_of_effects(effects.len(), seen) } else { extras::shelf_of_looks(count, seen) };
        let scroll = shelf.row_at(self.scroll);
        let detail = self.detail((0..count).filter(|at| extras::sees_look(&shelf, scroll, *at)));
        let looks: Vec<(&Look, Seen)> = self.looks().into_iter().map(|look| (look, self.small.of(look, detail))).collect();
        let canvas = ui.canvas(350, seen as u32, |draw| {
            if extra == Extra::Effects {
                let icon = |own: &OwnEffect| Icon { number: own.effect.number, amount: own.amount, left: self.life(own).line() };
                let icons: Vec<Icon> = effects.iter().map(icon).collect();
                draw.layer((&icons, chosen, scroll, seen, hand), |draw| extras::draw_effects(draw, &shelf, scroll, &icons, chosen, hand));
            } else {
                let key: Vec<_> = looks.iter().map(|(look, seen)| (&look.figure, seen.step(), *look == &self.look)).collect();
                draw.layer((key, scroll, seen, hand), |draw| extras::draw_looks(draw, &shelf, scroll, &looks, &self.look, hand));
            }
        });
        let touch = canvas.follow_pointer().follow_wheel().touched();
        self.scroll = scroll;
        self.mouse.follow(Place::Shelf, touch.as_ref());
        let wish = touch.and_then(|touch| shelf.wish(&touch, scroll, &mut self.held));
        match (wish, extra) {
            (Some(Wish::Scroll(to)), _) => self.scroll = to,
            (Some(Wish::TakeOff), Extra::Effects) => self.effect = Some(None),
            (Some(Wish::Wear(id)), Extra::Effects) => self.effect = effects.get(extras::index(id)).map(|own| Some(own.effect.number)),
            (Some(Wish::Wear(id)), Extra::Looks) => {
                if let Some(look) = self.looks().get(extras::index(id)).copied().cloned() {
                    self.try_on(look);
                }
            }
            (Some(Wish::Wear(id)), Extra::Collectibles) => {
                if let Some(own) = self.collectibles.iter().flatten().nth(extras::index(id)).cloned() {
                    self.try_on(own.look.clone());
                    self.collectible = Some(own);
                }
            }
            _ => {}
        }
    }

    /// The avatar with its effect, and the buttons under it.
    fn draw_dressed(&mut self, ui: &mut Ui, extra: Extra, effects: &[OwnEffect], chosen: Option<u32>) {
        let facing = self.facing % FACINGS.len();
        // The client puts the middle of the avatar in the middle of its box: it goes up or down for the feet to stay where they are.
        let middle = standing::middle(&self.look, facing, FEET).1;
        let above = (2 * (middle - FEET.1) + FLOOR - DRESSED - GAP).clamp(1, TURNED - 2 * GAP - 2 * DRESSED);
        ui.canvas(133, above as u32, |draw| draw.layer((), |_| {}));
        ui.avatar(&self.look).large().facing(FACINGS[facing]).effect(chosen.unwrap_or_default());
        let top = above + 2 * GAP + DRESSED * 2;
        let (hand, lack, extra_rows) = (self.mouse.hand(Place::Below), self.lack(), self.extra());
        let own = effects.iter().find(|own| Some(own.effect.number) == chosen).filter(|_| extra == Extra::Effects);
        let life = own.map(|own| (self.life(own), if own.effect.name == own.effect.number.to_string() { "" } else { own.effect.name.as_str() }));
        let words = self.worn_words();
        let canvas = ui.canvas(133, (board::HEIGHT + extra_rows - top) as u32, |draw| {
            draw.layer((hand, lack, extra_rows, top, life, &words), |draw| {
                draw_turn(draw, (42, TURNED - top), hand);
                draw_reset(draw, (101, 260 - top), hand);
                match (life, &words) {
                    (Some((life, name)), _) => extras::draw_life(draw, (2, 292 - top), name, life),
                    (None, Some((name, kind))) => draw_label(draw, (2, 292 - top), name, kind),
                    _ => {}
                }
                draw_save(draw, (2, 344 + extra_rows - top), lack, hand);
            });
        });
        let canvas = if hand.on(board::RESET) == Feel::Still { canvas } else { canvas.tip(Hotel.translate("Go back to the clothes you wear")) };
        let touch = canvas.follow_pointer().touched();
        self.mouse.follow(Place::Below, touch.as_ref());
        if let Some(click) = touch.and_then(|touch| touch.clicked()).and_then(board::click) {
            self.follow(click);
        }
    }

    fn draw_colors(&mut self, board: &mut Board) {
        let part = self.part();
        let worn = self.look.garment(part);
        let areas = worn.as_ref().and_then(|worn| self.choices.iter().find(|choice| choice.number == worn.number)).map_or(0, |choice| choice.colors);
        let inks = self.inks();
        let chosen = worn.map(|worn| painted(part, worn.number, areas, Some(&worn), &inks).colors).filter(|colors| !colors.is_empty());
        // Without anything to paint, the colour is for the next garment.
        let (is_for_the_next, chosen) = (chosen.is_none(), chosen.unwrap_or_else(|| vec![inks.get(0)]));
        let palette = Palette { colors: &self.colors, chosen: &chosen, line: self.line_of_colors };
        let Some(touch) = board.colors.draw(|draw| palette.draw(draw)).follow_wheel().touched() else { return };
        if let Gesture::Wheel(steps) = touch.gesture {
            self.line_of_colors = (self.line_of_colors - steps).clamp(0, palette.last_line());
        } else if touch.id == Some(palette::SCROLL) {
            if matches!(touch.gesture, Gesture::Pressed | Gesture::Dragged) {
                self.line_of_colors = palette.line_at(touch.at.y);
            }
        } else if let Some(step) = touch.clicked().and_then(palette::step) {
            self.line_of_colors = (self.line_of_colors + step).clamp(0, palette.last_line());
        } else if let Some(colors) = touch.clicked().and_then(|id| palette.painted(id)) {
            if is_for_the_next {
                inks::choose(&mut self.last_inks, part, &colors);
            } else {
                self.look.recolor(part, &colors);
            }
        }
    }

    /// The name and the kind of what is worn, in its tab. Its name is asked only once.
    fn worn_words(&mut self) -> Option<(String, String)> {
        if self.extra.is_some() {
            let is_whole = self.extra == Some(Extra::Collectibles) && self.tried_collectible().is_some();
            return is_whole.then(|| (Hotel.translate("NFT look"), Hotel.translate("It is worn whole")));
        }
        let part = self.part();
        let number = self.look.garment(part).filter(|_| part != LookPart::Body)?.number;
        if self.words.as_ref().is_none_or(|(known, _)| *known != number) {
            let kind = self.catalog.kind(self.choices.iter().find(|choice| choice.number == number)?);
            let name = self.catalog.name(number).unwrap_or_else(|| Hotel.translate(parts::name_of(part)));
            self.words = Some((number, (name, kind)));
        }
        let (_, (name, kind)) = self.words.as_ref()?;
        let kind = Hotel.translate(kind.reads());
        let more = match () {
            () if self.is_missing(number) => Some("not yours"),
            () if self.favourites.contains(&number) => Some("favourite"),
            () => None,
        };
        Some((name.clone(), more.map_or_else(|| kind.clone(), |more| format!("{kind} · {}", Hotel.translate(more)))))
    }

    fn draw_paper(&mut self, board: &mut Board) {
        let lack = self.lack();
        let can_stretch = self.can_stretch(&self.shelf_of(self.sorted.as_deref().unwrap_or_default()).seen(shelf::HEIGHT + self.lift()));
        let paper = Paper {
            can_stretch,
            page: self.page,
            part: self.part(),
            gender: self.look.gender,
            filter: self.has_filters.then_some(self.filter),
            search: self.search.is_some().then(|| !self.is_searching() || self.sorted.as_ref().is_some_and(|groups| !groups.is_empty())),
            shows_missing: self.shows_missing,
            first: self.first,
            age: self.age,
            lack,
            taller: self.extra(),
            hand: self.mouse.hand(Place::Paper),
            note: (self.owned.is_none() && self.sorted.as_ref().is_some_and(Vec::is_empty) && !self.is_searching()).then_some(ENTER_AGAIN),
        };
        let touch = board.paper.draw(|draw| paper.draw(draw)).follow_pointer().touched();
        self.mouse.follow(Place::Paper, touch.as_ref());
        let is_on_missing = self.mouse.hand(Place::Paper).on(board::MISSING) != Feel::Still;
        board.hint.show(is_on_missing);
        if is_on_missing {
            board.hint.draw(|draw| draw_tip(draw, &Hotel.translate("Clothes you do not have"), false));
        }
        let Some(touch) = touch else { return };
        if let Some(rows) = board::rows_of(&touch, 0) {
            self.rows = rows;
        } else if let Some(click) = touch.clicked().and_then(board::click) {
            self.follow(click);
        }
    }

    fn draw_label(&mut self, board: &mut Board) {
        let words = self.worn_words();
        let has_words = words.is_some();
        board.label.show(has_words);
        if let Some((name, kind)) = words {
            let touch = board.label.draw(|draw| draw.layer((&name, &kind), |draw| draw_label(draw, (0, 0), &name, &kind))).follow_pointer().touched();
            self.mouse.follow(Place::Label, touch.as_ref());
            if self.mouse.is_at(Place::Label) {
                board.whole.draw(|draw| draw.layer(&name, |draw| draw_tip(draw, &name, true)));
            }
        }
        let hand = self.mouse.hand(Place::Reset);
        let touch = board.reset.draw(|draw| draw.layer(hand, |draw| draw_reset(draw, (0, 0), hand))).follow_pointer().touched();
        self.mouse.follow(Place::Reset, touch.as_ref());
        if self.mouse.is_at(Place::Reset) {
            board.tip.draw(|draw| draw_tip(draw, &Hotel.translate("Go back to the clothes you wear"), false));
        }
        board.whole.show(has_words && self.mouse.is_at(Place::Label));
        board.tip.show(self.mouse.is_at(Place::Reset));
        if touch.is_some_and(|touch| touch.clicked().is_some()) {
            self.reset();
        }
    }

    /// Takes off everything that was tried on.
    fn reset(&mut self) {
        let Some(me) = Me.user() else { return };
        self.choose_gender(me.look.gender);
        self.look = me.look;
        (self.line_of_colors, self.effect) = (0, None);
    }

    fn follow(&mut self, click: Click) {
        let was_open = self.menu.take();
        match click {
            Click::Wardrobe => self.hides_wardrobe = !self.hides_wardrobe,
            Click::Turn => self.facing += 1,
            Click::Save => {
                self.save();
                self.mouse = Mouse::default();
                Self::PANEL.close();
            }
            Click::Reset => self.reset(),
            Click::Buy => Page::Catalog.open(),
            Click::Menu(menu) => self.menu = (was_open != Some(menu)).then_some(menu),
            Click::Filter(filter) => (self.filter, self.scroll, self.sorted) = (filter, 0, None),
            Click::Search => {
                self.search = if self.search.is_some() { None } else { Some(String::new()) };
                (self.scroll, self.sorted) = (0, None);
            }
            Click::Missing => (self.shows_missing, self.scroll, self.sorted) = (!self.shows_missing, 0, None),
            Click::Part(part) => self.choose_part(part),
            Click::Gender(gender) => self.choose_gender(gender),
            Click::Keep(place) => self.keep(place),
            Click::Wear(place) => self.take_from_wardrobe(place),
        }
    }

    fn keep(&mut self, place: u32) {
        if !self.can_save() || !Self::has_place(place) {
            return;
        }
        let Some(kept) = self.wardrobe.get_mut(place as usize - 1) else { return };
        *kept = Some(self.look.clone());
        self.tell_kept(place);
        self.ask_pictures();
    }

    fn tell_kept(&self, place: u32) {
        if place <= SAVED_PLACES {
            Looks.save(place, &self.look);
        } else {
            let gender = if self.look.gender == Gender::Female { "F" } else { "M" };
            Outgoing::SaveWardrobeOutfit.send((place as i32, self.look.figure.clone(), gender.to_owned()));
        }
    }

    fn take_from_wardrobe(&mut self, place: u32) {
        if let Some(look) = self.wardrobe.get(place as usize - 1).cloned().flatten() {
            self.choose_gender(look.gender);
            self.look = look;
        }
    }

    fn draw_body(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            if let Some(extra) = self.extra {
                self.draw_extra(ui, extra);
                let (count, seen) = (self.looks().len(), shelf::HEIGHT + self.extra());
                let shelf = extras::shelf_of_looks(count, seen);
                let detail = self.detail((0..count).filter(|at| extras::sees_look(&shelf, shelf.row_at(self.scroll), *at)));
                return self.draw_wardrobe(ui, detail);
            }
            view_board(ui, (self.rows, self.lift() > 0), |board| {
                self.draw_search(board);
                self.sort();
                self.draw_paper(board);
                self.draw_shelf(board);
                self.draw_colors(board);
                self.draw_me(board);
                self.draw_label(board);
                self.draw_menu(board);
            });
            let detail = self.detail(std::iter::empty());
            self.draw_wardrobe(ui, detail);
        });
    }

    /// The detail of the small pictures: the finest in which the wardrobe and these looks of the open tab fit in the window.
    fn detail(&self, seen: impl Iterator<Item = usize>) -> usize {
        let looks = self.looks();
        let wardrobe = self.wardrobe.iter().flatten().filter(|_| !self.hides_wardrobe);
        self.small.detail(wardrobe.chain(seen.filter_map(|at| looks.get(at).copied())))
    }

    fn draw_wardrobe(&mut self, ui: &mut Ui, detail: usize) {
        if self.hides_wardrobe {
            return;
        }
        let (mut clicked, can_save, mut mouse) = (None, self.can_save(), self.mouse);
        ui.boxed(|ui| {
            for line in 0..PLACES_IN_COLUMN {
                ui.row(|ui| {
                    for column in 0..COLUMNS {
                        let at = column * PLACES_IN_COLUMN + line;
                        let (place, look) = (at as u32 + 1, self.wardrobe[at].as_ref());
                        let (seen, can_keep) = (look.map(|look| (look, self.small.of(look, detail))), can_save && Self::has_place(place));
                        let state = seen.as_ref().map(|(look, seen)| (look.figure.clone(), seen.step()));
                        let hand = self.mouse.hand(Place::Wardrobe(place));
                        let canvas = ui.canvas(61, 46, |draw| {
                            draw.layer((place, state, hand.on(FACE + place)), |draw| draw_place(draw, place, seen.as_ref(), hand));
                            draw.layer((place, can_keep, look.is_some(), hand), |draw| draw_arrows(draw, place, can_keep, look.is_some(), hand));
                        });
                        let touched = canvas.follow_pointer().touched();
                        mouse.follow(Place::Wardrobe(place), touched.as_ref());
                        clicked = touched.and_then(|touch| touch.clicked()).and_then(board::click).or(clicked.take());
                    }
                });
            }
        })
        .style(Style::new().color(Color::of(0xCBCBCB)).border(Color::BLACK, 1).round(7))
        .padding(5)
        .width(139)
        .height(371 + self.extra() as u32);
        self.mouse = mouse;
        if let Some(click) = clicked {
            self.follow(click);
        }
    }

    fn draw_menu(&mut self, board: &mut Board) {
        board.menu.show(self.menu.is_some());
        let Some(menu) = self.menu else { return };
        let hand = self.mouse.hand(Place::Menu);
        let touch = board.menu.draw(|draw| draw.layer((matches!(menu, Menu::First), hand), |draw| draw_menu(draw, menu, hand))).follow_pointer().touched();
        self.mouse.follow(Place::Menu, touch.as_ref());
        let Some(at) = touch.and_then(|touch| touch.clicked()) else { return };
        match menu {
            Menu::First => self.first = FIRSTS.get(at as usize).map_or(self.first, |(first, _)| *first),
            Menu::Age => self.age = AGES.get(at as usize).map_or(self.age, |(age, _)| *age),
        }
        (self.menu, self.scroll, self.sorted) = (None, 0, None);
    }

    fn draw_me(&mut self, board: &mut Board) {
        // The client writes in it how large the canvas is. Told anew each time, the window would be drawn without end.
        (self.sight.zoom, self.sight.corner) = (LARGE, Point::default());
        let facing = FACINGS[self.facing % FACINGS.len()];
        board
            .me
            .draw(|draw| {
                for (line, half) in (0..).zip(SHADOW) {
                    draw.rect((FEET.0 - half, FEET.1 - 9 + line), (2 * half as u32, 1)).color(Color::of(0xC8C5BC));
                }
                draw.avatar(&self.look, standing::middle(&self.look, facing as usize, FEET)).facing(facing);
            })
            .zoom(LARGE)
            .follow_wheel()
            .sight(&mut self.sight);
    }
}

#[events]
impl Events for LookOrganizer {
    /// Who installs it inside of the hotel has already missed the message with their claimed clothes.
    fn started(&mut self, _: &Started) {
        if self.owned.is_none() && Me.about().is_some() {
            Notifications.alert("Look organizer", ENTER_AGAIN);
        }
    }

    fn page_opening(&mut self, window: &mut Opening) {
        if window.page != Page::LookEditor || !self.replaces_editor {
            return;
        }
        if self.begin() {
            window.cancel();
            Self::PANEL.open();
        }
    }

    fn wardrobe(&mut self, wardrobe: &Wardrobe) {
        for saved in &wardrobe.looks {
            if let Some(place) = (saved.place as usize).checked_sub(1).and_then(|at| self.wardrobe.get_mut(at)) {
                *place = Some(saved.look.clone());
            }
        }
        if self.owned.is_none() {
            self.sorted = None;
        }
        self.ask_pictures();
    }

    fn web_reply(&mut self, reply: &WebReply) {
        self.small.answered(reply);
        self.ask_pictures();
        if !self.is_drawing {
            self.is_drawing = true;
            self.draw_pictures();
        }
    }

    fn featured_looks(&mut self, featured: &FeaturedLooks) {
        self.featured = Some(featured.looks.clone());
        self.ask_pictures();
    }

    fn collectible_looks(&mut self, collectibles: &CollectibleLooks) {
        self.collectibles = Some(collectibles.looks.clone());
        self.ask_pictures();
    }

    #[packets(Incoming::FigureSetIds, Incoming::AvatarEffects, Incoming::AvatarEffectAdded, Incoming::AvatarEffectActivated)]
    fn packet_in(&mut self, packet: &mut PacketIn) {
        let mut note = |kind: i32, seconds: i32, is_permanent| {
            if let (Ok(kind), Ok(seconds)) = (u32::try_from(kind), u32::try_from(seconds)) {
                self.spans.insert(kind, Span { seconds, is_permanent });
            }
        };
        match packet.name {
            Incoming::AvatarEffects => {
                let effects: Vec<(i32, i32, i32, i32, i32, bool)> = packet.read().unwrap_or_default();
                effects.into_iter().for_each(|(kind, _, seconds, _, _, is_permanent)| note(kind, seconds, is_permanent));
            }
            Incoming::AvatarEffectAdded => {
                if let Some((kind, _, seconds, is_permanent)) = packet.read::<(i32, i32, i32, bool)>() {
                    note(kind, seconds, is_permanent);
                }
            }
            Incoming::AvatarEffectActivated => {
                if let Some((kind, seconds, is_permanent)) = packet.read() {
                    note(kind, seconds, is_permanent);
                }
            }
            _ => {
                if let Some(sets) = packet.read::<Vec<i32>>() {
                    self.owned = Some(sets.into_iter().filter_map(|set| u32::try_from(set).ok()).collect());
                    self.sorted = None;
                }
            }
        }
    }
}

#[actions]
impl LookOrganizer {
    /// Opens your clothes in order.
    #[command("clothes")]
    #[command("ropa")]
    fn show(&mut self) {
        if self.begin() {
            Self::PANEL.open();
        } else {
            Chat.notice("Enter a room first");
        }
    }

    #[window("Change your look", width = 675)]
    fn panel(&mut self, ui: &mut Ui) {
        if !self.is_ready && !self.begin() {
            ui.text("Enter a room first");
            return;
        }
        let before = self.look.clone();
        let name = Me.user().map(|me| me.name).unwrap_or_default();
        ui.header(name + &"\u{A0}".repeat(24), |ui| {
            let (hand, has_wardrobe) = (self.mouse.hand(Place::Band), !self.hides_wardrobe);
            let touch = ui.canvas(336, 72, |draw| draw.layer((hand, has_wardrobe), |draw| draw_band(draw, hand, has_wardrobe))).follow_pointer().touched();
            self.mouse.follow(Place::Band, touch.as_ref());
            if let Some(click) = touch.and_then(|touch| touch.clicked()).and_then(board::click) {
                self.follow(click);
            }
        })
        .style(Style::new().image(image!("band.png")).ink(Color::WHITE));
        // The first time, the tab before this one is still the open one.
        let is_going = std::mem::take(&mut self.goes_to_hats);
        if is_going {
            ui.open_tab(HATS);
        }
        for (at, (title, picture)) in TABS.into_iter().enumerate() {
            ui.tab(title, |ui| {
                match at {
                    _ if is_going => {}
                    0..CLOTHES => self.go_to_page(at),
                    _ => self.go_to_extra(EXTRAS[at - CLOTHES]),
                }
                self.draw_body(ui);
            })
            .icon(picture);
        }
        self.changes.note(&before, &self.look);
        if before != self.look {
            inks::remember(&mut self.last_inks, &self.look);
        }
        if Me.user().is_some_and(|me| me.look == self.look) {
            self.changes.clear();
        }
    }

    #[settings]
    fn options(&mut self, ui: &mut Ui) {
        ui.toggle("Separate by categories", &mut self.has_sections)
            .help("Without it, the clothes follow one another and only their marks tell them apart");
        let had_filters = self.has_filters;
        ui.toggle("Show the bar of All, Favourites and the others", &mut self.has_filters).help("Without it, all the clothes are always seen. First and Order stay");
        if self.has_filters != had_filters {
            (self.filter, self.scroll, self.sorted) = (Filter::All, 0, None);
        }
        ui.toggle("Open it in the place of the window of always", &mut self.replaces_editor);
    }
}
