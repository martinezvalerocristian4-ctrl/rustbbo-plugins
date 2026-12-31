//! The looks of the wardrobe as small as in the original.
//!
//! The client can draw an avatar this small, but in 1.7.0 it blinks on fast screens. Here the picture comes from Habbo, is made half as
//! large in the same way, and is drawn as any other drawing, which does not blink.

use std::collections::BTreeMap;

use plugins::prelude::*;

const ADDRESS: &str = "https://www.habbo.com/habbo-imaging/avatarimage";
const NAME: &str = concat!("look-organizer/", env!("CARGO_PKG_VERSION"));
const TAG: &str = "small:";
/// The client asks for no more at the same time.
const TOGETHER: usize = 4;
/// Enough for the wardrobe, the looks of the moment and `MOST_ASKED` collectibles.
const MOST_KEPT: usize = 600;
pub const MOST_ASKED: usize = 500;
/// Where the picture goes in its box of 30 x 46: its feet are over the edge.
const PLACE: (i32, i32) = (-1, -6);
/// No picture of an avatar is larger.
const LARGEST: u32 = 256;
/// What the client draws in all the canvases of a window, less what is not a small picture. It leaves out what comes after.
const ROOM: Cost = Cost { figures: 8_500, points: 46_000 };
/// What a picture takes at the most in each of its details, from the finest: the wardrobe fits in the first.
const DETAILS: [Cost; 3] = [Cost { figures: 500, points: 2_800 }, Cost { figures: 230, points: 1_250 }, Cost { figures: 145, points: 800 }];
/// How many patches go in a polygon, which has 64 corners at the most, and the corners of each.
const JOINED: usize = 10;
const CORNERS: usize = 6;
/// How different the colours that become only one can be, for a picture to take less. The last is any of them.
const STEPS: [u32; 5] = [16, 32, 64, 128, 256];

/// What a drawing takes of what the client draws in a window.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Cost {
    figures: usize,
    points: usize,
}

impl Cost {
    fn fits(self, room: Self) -> bool {
        self.figures <= room.figures && self.points <= room.points
    }
}

/// Its colour and how much it covers.
type Pixel = (u32, u8);

/// Some pixels of the same colour, one beside another and one below another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patch {
    pub corner: (i32, i32),
    pub size: (u32, u32),
    pub color: u32,
    pub opacity: u8,
}

/// A picture made of figures: the patches of the same colour go together in polygons, for them to be fewer.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Drawing {
    patches: Vec<Patch>,
    polygons: Vec<Joint>,
}

/// The corners of some patches that are drawn at once, and their colour.
type Joint = (Vec<(i32, i32)>, u32, u8);

/// A picture in each of its details, with all its colours if it can be or with as many as fit. A plugin has little time for each thing,
/// so only the first one is made when it comes, and the others little by little.
#[derive(Debug, Default)]
struct Drawings {
    pixels: Vec<Pixel>,
    across: usize,
    /// How many of `STEPS` have been tried.
    tried: usize,
    made: Vec<Drawing>,
}

impl Drawings {
    fn new(pixels: Vec<Pixel>, across: usize) -> Self {
        let mut drawings = Self { pixels, across, ..Self::default() };
        drawings.make(&joined(&drawings.pixels, across));
        drawings
    }

    /// The details in which these patches fit.
    fn make(&mut self, patches: &[Patch]) {
        while let Some(most) = DETAILS.get(self.made.len()) {
            let drawing = Drawing::new(patches.to_vec(), *most);
            if !drawing.cost().fits(*most) {
                return;
            }
            self.made.push(drawing);
        }
    }

    fn is_whole(&self) -> bool {
        self.made.len() == DETAILS.len() || self.tried == STEPS.len()
    }

    /// Tries with fewer colours.
    fn go_on(&mut self) {
        let patches = joined(&plainer(&self.pixels, STEPS[self.tried]), self.across);
        self.tried += 1;
        self.make(&patches);
    }

    /// What it takes in a detail. One that is not made yet takes as much as it can, for the window never to have more than fits: what the
    /// client once leaves out does not come back until it changes.
    fn cost(&self, detail: usize) -> Cost {
        self.made.get(detail).map_or(DETAILS[detail], Drawing::cost)
    }
}

#[derive(Debug, Default)]
enum Picture {
    #[default]
    Asked,
    Missing,
    Drawn(Drawings),
}

/// The small pictures of the looks, by their figure.
#[derive(Debug, Default)]
pub struct Small(BTreeMap<String, Picture>);

/// What is known of a small picture.
pub enum Seen<'s> {
    Waiting,
    Missing,
    /// In this detail.
    Here(&'s Drawing, usize),
}

/// A look in a box of 30 x 46 that starts in this corner.
pub fn draw_small(draw: &mut Sketch, (x, y): (i32, i32), look: &Look, seen: &Seen<'_>) {
    match seen {
        Seen::Waiting => {}
        Seen::Missing => _ = draw.avatar(look, (x + 15, y + 44)).facing(Direction::South),
        Seen::Here(drawing, _) => {
            let place = |(right, down): (i32, i32)| (right + PLACE.0 + x, down + PLACE.1 + y);
            for patch in &drawing.patches {
                draw.rect(place(patch.corner), patch.size).color(Color::of(patch.color)).opacity(patch.opacity);
            }
            for (corners, color, opacity) in &drawing.polygons {
                draw.polygon(corners.iter().map(|corner| place(*corner))).color(Color::of(*color)).opacity(*opacity);
            }
        }
    }
}

impl Seen<'_> {
    /// What changes its drawing.
    pub fn step(&self) -> usize {
        match self {
            Seen::Waiting => 0,
            Seen::Missing => 1,
            Seen::Here(_, level) => 2 + level,
        }
    }
}

impl Small {
    /// Asks for the pictures that are not here, a few at a time.
    pub fn ask<'l>(&mut self, looks: impl Iterator<Item = &'l Look>) {
        let mut waiting = self.0.values().filter(|picture| matches!(picture, Picture::Asked)).count();
        for look in looks {
            if waiting >= TOGETHER {
                return;
            }
            if self.0.contains_key(&look.figure) {
                continue;
            }
            if self.0.len() >= MOST_KEPT {
                self.0.retain(|_, picture| matches!(picture, Picture::Asked));
            }
            let request = Request::get(ADDRESS)
                .query("figure", &look.figure)
                .query("direction", 4)
                .query("head_direction", 4)
                .query("size", "m")
                .header("User-Agent", NAME)
                .tag(format!("{TAG}{}", look.number()));
            Web.request(&request);
            self.0.insert(look.figure.clone(), Picture::Asked);
            waiting += 1;
        }
    }

    pub fn answered(&mut self, reply: &WebReply) {
        let Some(number) = reply.tag.strip_prefix(TAG) else { return };
        let Some((_, picture)) = self.0.iter_mut().find(|(figure, picture)| matches!(picture, Picture::Asked) && number_of(figure) == number) else {
            return;
        };
        let drawn = reply.is_fine().then(|| halved(&reply.body)).flatten();
        *picture = drawn.map_or(Picture::Missing, |(pixels, across)| Picture::Drawn(Drawings::new(pixels, across)));
    }

    /// Makes a little more of the details that are not made yet. It says whether there is more to do.
    pub fn go_on(&mut self) -> bool {
        let mut left = self.0.values_mut().filter_map(|picture| match picture {
            Picture::Drawn(drawings) if !drawings.is_whole() => Some(drawings),
            _ => None,
        });
        if let Some(drawings) = left.next() {
            drawings.go_on();
            return !drawings.is_whole() || left.next().is_some();
        }
        false
    }

    /// Those that did not come can be asked for again.
    pub fn retry(&mut self) {
        self.0.retain(|_, picture| !matches!(picture, Picture::Missing));
    }

    /// The finest detail in which all these looks fit in the window.
    pub fn detail<'l>(&self, looks: impl Iterator<Item = &'l Look>) -> usize {
        let mut costs = [Cost::default(); DETAILS.len()];
        for look in looks {
            if let Some(Picture::Drawn(drawings)) = self.0.get(&look.figure) {
                for (detail, all) in costs.iter_mut().enumerate() {
                    let one = drawings.cost(detail);
                    *all = Cost { figures: all.figures + one.figures, points: all.points + one.points };
                }
            }
        }
        costs.iter().position(|cost| cost.fits(ROOM)).unwrap_or(DETAILS.len() - 1)
    }

    pub fn of(&self, look: &Look, detail: usize) -> Seen<'_> {
        match self.0.get(&look.figure) {
            None | Some(Picture::Asked) => Seen::Waiting,
            Some(Picture::Missing) => Seen::Missing,
            Some(Picture::Drawn(drawings)) => drawings.made.get(detail).map_or(Seen::Waiting, |drawing| Seen::Here(drawing, detail)),
        }
    }
}

trait Numbered {
    fn number(&self) -> String;
}

impl Numbered for Look {
    fn number(&self) -> String {
        number_of(&self.figure)
    }
}

/// A figure can be longer than a tag.
fn number_of(figure: &str) -> String {
    let hash = figure.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:x}")
}

/// The picture at half its size, as the client does it: each pixel is the middle of four, and those that are clear do not count.
fn halved(png: &[u8]) -> Option<(Vec<Pixel>, usize)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = reader.info().size();
    if width == 0 || height == 0 || width > LARGEST || height > LARGEST {
        return None;
    }
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut bytes).ok()?;
    if frame.color_type != png::ColorType::Rgba {
        return None;
    }
    let (width, height) = (width as usize, height as usize);
    let (across, down) = (width / 2, height / 2);
    let mut pixels = Vec::with_capacity(across * down);
    for y in 0..down {
        for x in 0..across {
            let mut sum = [0_u32; 4];
            for (right, below) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let at = ((2 * y + below) * width + 2 * x + right) * 4;
                let alpha = u32::from(bytes[at + 3]);
                (0..3).for_each(|part| sum[part] += u32::from(bytes[at + part]) * alpha);
                sum[3] += alpha;
            }
            let part = |part: usize| (sum[part] + sum[3] / 2).checked_div(sum[3]).unwrap_or_default();
            pixels.push(((part(0) << 16) | (part(1) << 8) | part(2), ((sum[3] * 100 + 510) / 1020) as u8));
        }
    }
    Some((pixels, across))
}

/// The same pixels with fewer colours: those that are alike become the one in the middle of them.
fn plainer(pixels: &[Pixel], step: u32) -> Vec<Pixel> {
    let parts = |(color, opacity): Pixel| [color >> 16, (color >> 8) & 0xFF, color & 0xFF, u32::from(opacity)];
    let kind = |pixel: Pixel| parts(pixel).iter().fold(0, |kind, part| (kind << 8) | (part / step));
    let mut alike = BTreeMap::<u32, ([u32; 4], u32)>::new();
    for pixel in pixels.iter().filter(|pixel| pixel.1 > 0) {
        let (sum, count) = alike.entry(kind(*pixel)).or_default();
        sum.iter_mut().zip(parts(*pixel)).for_each(|(sum, part)| *sum += part);
        *count += 1;
    }
    let middle = |pixel: Pixel| {
        let ([red, green, blue, opacity], count) = alike[&kind(pixel)];
        (((red / count) << 16) | ((green / count) << 8) | (blue / count), (opacity / count) as u8)
    };
    pixels.iter().map(|pixel| if pixel.1 > 0 { middle(*pixel) } else { (0, 0) }).collect()
}

impl Drawing {
    /// Puts together the patches of the colours that have more of them, until the rest fits.
    fn new(patches: Vec<Patch>, most: Cost) -> Self {
        let mut colors = BTreeMap::<Pixel, Vec<Patch>>::new();
        let mut figures = patches.len();
        patches.into_iter().for_each(|patch| colors.entry((patch.color, patch.opacity)).or_default().push(patch));
        let mut groups: Vec<&[Patch]> = colors.values().flat_map(|patches| patches.chunks(JOINED)).collect();
        groups.sort_by_key(|group| std::cmp::Reverse(group.len()));
        let (mut drawing, mut points) = (Self::default(), 0);
        for group in groups {
            let corners = group.len() * CORNERS;
            if figures > most.figures && group.len() > 1 && points + corners <= most.points {
                drawing.polygons.push((polygon(group), group[0].color, group[0].opacity));
                (figures, points) = (figures + 1 - group.len(), points + corners);
            } else {
                drawing.patches.extend(group);
            }
        }
        drawing
    }

    fn cost(&self) -> Cost {
        Cost { figures: self.patches.len() + self.polygons.len(), points: self.polygons.iter().map(|(corners, ..)| corners.len()).sum() }
    }
}

/// Only one polygon for patches that do not touch. It goes from one to the next down a line that it later goes up, so nothing of the
/// line is filled. The patches come from top to bottom.
fn polygon(patches: &[Patch]) -> Vec<(i32, i32)> {
    let line = patches[0].corner.0;
    let around = |patch: &Patch| {
        let (left, top) = patch.corner;
        let (right, bottom) = (left + patch.size.0 as i32, top + patch.size.1 as i32);
        [(line, top), (right, top), (right, bottom), (left, bottom), (left, top), (line, top)]
    };
    patches.iter().flat_map(around).collect()
}

/// The fewer drawings the better, so the pixels that are alike go together.
fn joined(pixels: &[Pixel], across: usize) -> Vec<Patch> {
    let down = pixels.len() / across;
    let mut is_done = vec![false; pixels.len()];
    let mut patches = Vec::new();
    for y in 0..down {
        for x in 0..across {
            let at = y * across + x;
            let pixel = pixels[at];
            if is_done[at] || pixel.1 == 0 {
                continue;
            }
            let is_alike = |at: usize| !is_done[at] && pixels[at] == pixel;
            let is_row = |y: usize, wide: usize| (x..x + wide).all(|x| is_alike(y * across + x));
            let is_column = |x: usize, tall: usize| (y..y + tall).all(|y| is_alike(y * across + x));
            let wide = (x..across).take_while(|x| is_column(*x, 1)).count();
            let tall = (y..down).take_while(|y| is_row(*y, wide)).count();
            let tallest = (y..down).take_while(|y| is_row(*y, 1)).count();
            let beside = (x..across).take_while(|x| is_column(*x, tallest)).count();
            let (wide, tall) = if beside * tallest > wide * tall { (beside, tallest) } else { (wide, tall) };
            for y in y..y + tall {
                is_done[y * across + x..][..wide].fill(true);
            }
            patches.push(Patch { corner: (x as i32, y as i32), size: (wide as u32, tall as u32), color: pixel.0, opacity: pixel.1 });
        }
    }
    patches
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.write_header().unwrap().write_image_data(pixels).unwrap();
        bytes
    }

    #[test]
    fn four_pixels_become_one_and_the_clear_ones_give_no_colour() {
        let (red, clear) = ([200, 0, 0, 255], [0, 0, 0, 0]);
        let pixels = [red, red, red, clear, red, red, red, clear].concat();
        assert_eq!(halved(&png_of(4, 2, &pixels)), Some((vec![(0xC8_00_00, 100), (0xC8_00_00, 50)], 2)));
    }

    #[test]
    fn alike_pixels_go_together_and_cover_the_same() {
        let (a, b, none) = ((1, 100), (2, 100), (0, 0));
        let pixels = [a, a, b, a, a, b, none, b, b];
        let patches = joined(&pixels, 3);
        assert_eq!(patches.len(), 3);
        assert_eq!(patches.iter().map(|patch| patch.size.0 * patch.size.1).sum::<u32>(), 8);
    }

    #[test]
    fn what_is_not_a_picture_is_missing() {
        assert_eq!(halved(b"<html>"), None);
        assert_eq!(halved(&png_of(300, 2, &[0; 2400])), None);
    }

    /// As the client fills a drawing, a row of pixels after another.
    fn painted(drawing: &Drawing, across: usize, down: usize) -> Vec<Pixel> {
        let mut pixels = vec![(0, 0); across * down];
        let mut paint = |x: i32, y: i32, pixel| {
            let pixel_before = std::mem::replace(&mut pixels[y as usize * across + x as usize], pixel);
            assert_eq!(pixel_before, (0, 0), "painted twice");
        };
        for patch in &drawing.patches {
            for y in 0..patch.size.1 as i32 {
                (0..patch.size.0 as i32).for_each(|x| paint(patch.corner.0 + x, patch.corner.1 + y, (patch.color, patch.opacity)));
            }
        }
        for (corners, color, opacity) in &drawing.polygons {
            assert!(corners.len() <= 64);
            for y in 0..down as i32 {
                let edges = corners.iter().zip(corners.iter().cycle().skip(1));
                let mut crossed: Vec<i32> = edges.filter(|(from, to)| (from.1 > y) != (to.1 > y)).map(|(from, to)| {
                    assert_eq!(from.0, to.0, "only lines that go straight down");
                    from.0
                }).collect();
                crossed.sort_unstable();
                crossed.chunks(2).for_each(|pair| (pair[0]..pair[1]).for_each(|x| paint(x, y, (*color, *opacity))));
            }
        }
        pixels
    }

    /// Of many colours, as the most dressed look: `colors` of them, that do not touch the same one.
    fn motley(colors: u32) -> Vec<Pixel> {
        (0..30 * 29).map(|at: u32| (at.wrapping_mul(2_654_435_761) >> 7) % colors).map(|color| ((color * 0x07_0B_05) & 0xFF_FFFF, 100)).collect()
    }

    #[test]
    fn a_picture_that_fits_keeps_all_its_pixels() {
        let pixels = motley(12);
        let drawing = Drawings::new(pixels.clone(), 30).made.remove(0);
        assert!(!drawing.polygons.is_empty() && drawing.cost().fits(DETAILS[0]));
        assert_eq!(painted(&drawing, 30, 29), pixels);
    }

    #[test]
    fn a_wardrobe_of_the_most_dressed_looks_fits_in_the_window() {
        let mut drawings = Drawings::new(motley(200), 30);
        while !drawings.is_whole() {
            drawings.go_on();
        }
        assert_eq!(drawings.made.len(), DETAILS.len());
        for (drawing, most) in drawings.made.iter().zip(DETAILS) {
            assert!(drawing.cost().fits(most), "{:?}", drawing.cost());
            assert!(painted(drawing, 30, 29).iter().all(|pixel| pixel.1 == 100));
        }
        let all = |detail: usize, looks: usize| Cost { figures: DETAILS[detail].figures * looks, points: DETAILS[detail].points * looks };
        let wardrobe = crate::board::PLACES;
        assert!(all(0, wardrobe).fits(ROOM) && all(1, wardrobe + 21).fits(ROOM) && all(2, wardrobe + 42).fits(ROOM));
    }
}
