use crate::model::*;
use plugins::prelude::*;
use plugins::ui::SlotTouch;

const MOST_FRIENDS: usize = 60;
const FOLDERS_SHOWN: usize = 5;
const FRIENDS_SHOWN: usize = 4;
// The icons use the numbers from 1 to 8.
const HANDLES: u32 = 1000;

// Ui remembers the open tab. The selection and the settings come from Contents.
#[derive(Default)]
pub struct FolderWindow {
    search: String,
}

impl FolderWindow {
    pub fn draw(&mut self, ui: &mut Ui<'_>, contents: &Contents) -> Option<Edit> {
        let mut edit = None;
        ui.tab("My folders", |ui| {
            let position = contents
                .folders
                .iter()
                .position(|c| Some(c.id) == contents.selected);
            if contents.folders.is_empty() {
                ui.text("Press New folder to create the first one.")
                    .centred();
            } else {
                edit = self.folders(ui, contents);
            }

            ui.row(|ui| {
                if ui.button("New folder").clicked() {
                    edit = Some(Edit::Create);
                }
                if position.is_none() && !contents.folders.is_empty() {
                    ui.text("Click a folder to change it.").small();
                }
            });

            if let Some(i) = position {
                let folder = &contents.folders[i];
                ui.id(("edit", folder.id), |ui| {
                    ui.group("Change the folder", |ui| {
                        if let Some(made) =
                            looks(ui, Some(folder.id), &folder.name, folder.color, folder.icon)
                        {
                            edit = Some(made);
                        }
                        if folder.is_others {
                            ui.text("The friends without a folder come here by themselves.")
                                .small();
                        } else if ui
                            .button("Delete the folder")
                            .confirm("Do you want to delete this folder?")
                            .clicked()
                        {
                            edit = Some(Edit::Delete(folder.id));
                        }
                    });
                });
            }

            ui.group("Your friends", |ui| {
                if let Some(made) = self.friends(ui, contents) {
                    edit = Some(made);
                }
            });
        });
        ui.tab("Settings", |ui| {
            ui.group("For new folders", |ui| {
                edit = looks(
                    ui,
                    None,
                    &contents.default_name,
                    contents.default_color,
                    contents.default_icon,
                );
            });
            let mut others = contents.use_others;
            let mut close = contents.close_others;
            if ui
                .toggle("Put those without a folder in Others", &mut others)
                .changed()
            {
                edit = Some(Edit::UseOthers(others));
            }
            if ui
                .toggle("Opening a folder closes the others", &mut close)
                .changed()
            {
                edit = Some(Edit::CloseOthers(close));
            }
        });
        edit
    }

    fn folders(&self, ui: &mut Ui<'_>, contents: &Contents) -> Option<Edit> {
        let mut edit = None;
        let rows = &contents.folders;
        ui.list(51 * rows.len().min(FOLDERS_SHOWN) as u32, |ui| {
            for c in rows {
                ui.id(("folder", c.id), |ui| {
                    let is_selected = Some(c.id) == contents.selected;
                    ui.row(|ui| {
                        let touch = ui
                            .slot(HANDLES + c.id)
                            .image(image!("handle.png"))
                            .tip("Drag it to change the order")
                            .touched();
                        match touch {
                            Some(SlotTouch::Clicked) => edit = Some(Edit::Select(c.id)),
                            Some(SlotTouch::Moved(from)) if from > HANDLES => {
                                edit = Some(Edit::Move {
                                    folder: from - HANDLES,
                                    to: c.id,
                                })
                            }
                            _ => {}
                        }
                        let row = ui.row(|ui| {
                            ui.image(picture_of(c.icon).0);
                            ui.column(|ui| {
                                let name = ui.text(&c.name).tip(&c.name);
                                if is_selected {
                                    name.bold().color(Color::rgb(0, 98, 134));
                                }
                                if c.online == 1 {
                                    ui.text("1 online").small();
                                } else {
                                    ui.text(format!("{} online", c.online)).small();
                                }
                            });
                        });
                        if row.clicked() {
                            edit = Some(Edit::Select(c.id));
                        }
                    });
                });
            }
        });
        edit
    }

    fn friends(&mut self, ui: &mut Ui<'_>, contents: &Contents) -> Option<Edit> {
        ui.row(|ui| {
            ui.input("Search", &mut self.search)
                .placeholder("Name of the friend")
                .longest(60);
            if ui.link("Clear").clicked() {
                self.search.clear();
            }
        });
        let search = self.search.trim().to_lowercase();
        let visible: Vec<_> = contents
            .friends
            .iter()
            .filter(|friend| {
                search.is_empty() || friend.name.to_lowercase().contains(search.as_str())
            })
            .collect();
        if visible.is_empty() {
            ui.text(if contents.friends.is_empty() {
                "You have no friends in the list."
            } else {
                "No friend matches the search."
            })
            .centred();
            return None;
        }
        if visible.len() > MOST_FRIENDS {
            let missing = visible.len() - MOST_FRIENDS;
            ui.text(format!("{missing} more. Write a name to see them."))
                .small();
        }
        let targets: Vec<_> = contents
            .folders
            .iter()
            .filter(|c| !c.is_others)
            .cloned()
            .collect();
        let mut edit = None;
        ui.id("friends", |ui| {
            let shown = FRIENDS_SHOWN - usize::from(contents.folders.len() >= FOLDERS_SHOWN);
            ui.list(68 * shown as u32 - 6, |ui| {
                for friend in visible.into_iter().take(MOST_FRIENDS) {
                    if let Some(made) = ui.id(friend.id, |ui| friend_row(ui, friend, &targets)) {
                        edit = Some(made);
                    }
                }
            });
        });
        edit
    }
}

fn friend_row(ui: &mut Ui<'_>, friend: &FriendRow, targets: &[FolderRow]) -> Option<Edit> {
    let mut current = targets
        .iter()
        .find(|c| Some(c.id) == friend.folder)
        .cloned();
    let mut has_changed = false;
    ui.row(|ui| {
        if !friend.figure.trim().is_empty() {
            let look = Look {
                figure: friend.figure.clone(),
                ..Look::default()
            };
            ui.avatar(&look).head();
        }
        has_changed = ui
            .pick(&friend.name, &mut current, targets)
            .none("No folder")
            .tip("Choose the folder to move them to")
            .changed();
    });
    has_changed.then(|| {
        current.map_or(Edit::TakeOut(friend.id), |c| Edit::PutIn {
            friend: friend.id,
            folder: c.id,
        })
    })
}

fn looks(
    ui: &mut Ui<'_>,
    id: Option<u32>,
    name: &str,
    mut color: Color,
    chosen: FolderIcon,
) -> Option<Edit> {
    let mut edit = None;
    let mut name = name.to_owned();
    ui.row(|ui| {
        if ui
            .input("Name", &mut name)
            .placeholder("New folder")
            .changed()
        {
            edit = Some(match id {
                Some(id) => Edit::Name(id, name),
                None => Edit::DefaultName(name),
            });
        }
        if ui.color("Colour", &mut color).changed() {
            edit = Some(match id {
                Some(id) => Edit::Color(id, color),
                None => Edit::DefaultColor(color),
            });
        }
    });
    ui.text("Icon").small().bold();
    ui.row(|ui| {
        for (i, icon) in FolderIcon::ALL.iter().copied().enumerate() {
            let (image, tip) = picture_of(icon);
            let touch = ui
                .slot(i as u32 + 1)
                .image(image)
                .active(icon == chosen)
                .tip(tip)
                .touched();
            if let Some(SlotTouch::Clicked) = touch {
                edit = Some(match id {
                    Some(id) => Edit::Icon(id, icon),
                    None => Edit::DefaultIcon(icon),
                });
            }
        }
    });
    edit
}

pub fn picture_of(icon: FolderIcon) -> (Image, &'static str) {
    match icon {
        FolderIcon::Folder => (image!("icon_folder.png"), "Folder"),
        FolderIcon::Lightning => (image!("icon_lightning.png"), "Lightning"),
        FolderIcon::Arrows => (image!("icon_arrows.png"), "Arrows"),
        FolderIcon::Heart => (image!("icon_heart.png"), "Heart"),
        FolderIcon::Star => (image!("icon_star.png"), "Star"),
        FolderIcon::Crown => (image!("icon_crown.png"), "Crown"),
        FolderIcon::Music => (image!("icon_music.png"), "Music"),
        FolderIcon::Diamond => (image!("icon_diamond.png"), "Diamond"),
    }
}
