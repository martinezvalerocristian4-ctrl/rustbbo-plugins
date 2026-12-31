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

/// Some pixels of the same colour, one beside another and one below another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patch {
    pub corner: (i32, i32),
    pub size: (u32, u32),
    pub color: u32,
    pub opacity: u8,
}

#[derive(Debug, Default)]
enum Picture {
    #[default]
    Asked,
    Missing,
    Drawn(Vec<Patch>),
}

/// The small pictures of the looks, by their figure.
#[derive(Debug, Default)]
pub struct Small(BTreeMap<String, Picture>);

/// What is known of a small picture.
pub enum Seen<'s> {
    Waiting,
    Missing,
    Here(&'s [Patch]),
}

/// A look in a box of 30 x 46 that starts in this corner.
pub fn draw_small(draw: &mut Sketch, (x, y): (i32, i32), look: &Look, seen: &Seen<'_>) {
    match seen {
        Seen::Waiting => {}
        Seen::Missing => _ = draw.avatar(look, (x + 15, y + 44)).facing(Direction::South),
        Seen::Here(patches) => {
            for patch in *patches {
                let corner = (patch.corner.0 + PLACE.0 + x, patch.corner.1 + PLACE.1 + y);
                draw.rect(corner, patch.size).color(Color::of(patch.color)).opacity(patch.opacity);
            }
        }
    }
}

impl Seen<'_> {
    /// What changes its drawing.
    pub fn step(&self) -> u8 {
        match self {
            Seen::Waiting => 0,
            Seen::Missing => 1,
            Seen::Here(_) => 2,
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
        let drawn = reply.is_fine().then(|| patches(&reply.body)).flatten();
        *picture = drawn.map_or(Picture::Missing, Picture::Drawn);
    }

    /// Those that did not come can be asked for again.
    pub fn retry(&mut self) {
        self.0.retain(|_, picture| !matches!(picture, Picture::Missing));
    }

    pub fn of(&self, look: &Look) -> Seen<'_> {
        match self.0.get(&look.figure) {
            None | Some(Picture::Asked) => Seen::Waiting,
            Some(Picture::Missing) => Seen::Missing,
            Some(Picture::Drawn(patches)) => Seen::Here(patches),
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
fn patches(png: &[u8]) -> Option<Vec<Patch>> {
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
    Some(joined(&pixels, across))
}

/// The fewer drawings the better, so the pixels that are alike go together.
fn joined(pixels: &[(u32, u8)], across: usize) -> Vec<Patch> {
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
            let wide = (x..across).take_while(|x| is_alike(y * across + x)).count();
            let tall = (y..down).take_while(|y| (x..x + wide).all(|x| is_alike(y * across + x))).count();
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
        let found = patches(&png_of(4, 2, &pixels)).unwrap();
        let patch = |x, opacity| Patch { corner: (x, 0), size: (1, 1), color: 0xC8_00_00, opacity };
        assert_eq!(found, [patch(0, 100), patch(1, 50)]);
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
        assert_eq!(patches(b"<html>"), None);
        assert_eq!(patches(&png_of(300, 2, &[0; 2400])), None);
    }
}
