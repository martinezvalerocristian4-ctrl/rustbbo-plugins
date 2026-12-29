use plugins::prelude::*;

use crate::model::{Edit, FolderRow, FriendRow};
use crate::window::picture_of;

const GREEN: Color = Color::rgb(114, 138, 64);
const GREY: Color = Color::rgb(0x8A, 0x8A, 0x92);
const WIDTH: i32 = 134;
const HEIGHT: i32 = 26;
const STEP: i32 = HEIGHT + 1;
const PER_COLUMN: usize = 8;
const LETTERS: usize = 13;

pub enum StripTouch {
    Makes(Edit),
    Closes,
}

fn shorten(name: &str, letters: usize) -> String {
    if name.chars().count() <= letters {
        return name.to_owned();
    }
    name.chars().take(letters - 1).chain(['…']).collect()
}

pub fn draw_strip(
    ui: &mut Ui<'_>,
    friend: &FriendRow,
    targets: &[FolderRow],
) -> Option<StripTouch> {
    ui.frame(GREEN);
    ui.text(shorten(&friend.name, LETTERS)).color(Color::WHITE);
    let mut edit = None;
    ui.popup(&mut true, |ui| edit = list(ui, friend, targets));
    let closes = ui.button("Cancel").clicked();
    edit.map(StripTouch::Makes)
        .or(closes.then_some(StripTouch::Closes))
}

fn list(ui: &mut Ui<'_>, friend: &FriendRow, targets: &[FolderRow]) -> Option<Edit> {
    let rows = targets.len().clamp(1, PER_COLUMN) as i32;
    let columns = targets.len().div_ceil(PER_COLUMN).max(1) as i32;
    let touch = ui
        .canvas(
            (columns * (WIDTH + 1) - 1) as u32,
            (rows * STEP - 1) as u32,
            |draw| {
                for (at, folder) in targets.iter().enumerate() {
                    let (x, y) = (
                        (at / PER_COLUMN) as i32 * (WIDTH + 1),
                        (at % PER_COLUMN) as i32 * STEP,
                    );
                    draw.rect((x, y), (WIDTH as u32, HEIGHT as u32))
                        .color(folder.color)
                        .id(folder.id);
                    draw.image(picture_of(folder.icon).0, (x + 3, y + 1))
                        .id(folder.id);
                    draw.text(shorten(&folder.name, LETTERS), (x + 31, y + 6))
                        .bold()
                        .color(Color::WHITE)
                        .id(folder.id);
                    if friend.folder == Some(folder.id) {
                        draw.image(image!("check.png"), (x + WIDTH - 18, y + 8))
                            .id(folder.id);
                    }
                }
                if targets.is_empty() {
                    draw.rect((0, 0), (WIDTH as u32, HEIGHT as u32))
                        .color(GREY)
                        .id(1);
                    draw.text("New folder", (8, 6))
                        .bold()
                        .color(Color::WHITE)
                        .id(1);
                }
            },
        )
        .touched()?;
    if touch.gesture != Gesture::Clicked {
        return None;
    }
    let id = touch.id?;
    Some(match friend.folder {
        _ if targets.is_empty() => Edit::Create,
        Some(current) if current == id => Edit::TakeOut(friend.id),
        _ => Edit::PutIn {
            friend: friend.id,
            folder: id,
        },
    })
}
