mod model;
mod strip;
mod window;

use plugins::prelude::*;

use self::model::{Contents, Edit, FolderIcon, FolderRow, FriendRow};
use self::strip::{StripTouch, draw_strip};
use self::window::{FolderWindow, picture_of};

const LONGEST_NAME: usize = 40;
const MOST_FOLDERS: usize = 50;
const PURPLE: Color = Color::rgb(0x8E, 0x5B, 0xC0);
const GREY: Color = Color::rgb(0x8A, 0x8A, 0x92);

#[saved]
struct Folder {
    id: u32,
    name: String,
    #[default(GREY)]
    color: Color,
    icon: FolderIcon,
    friends: Vec<i32>,
    is_open: bool,
    is_others: bool,
}

#[plugin]
struct FriendFolders {
    folders: Vec<Folder>,
    default_name: String,
    #[default(PURPLE)]
    default_color: Color,
    default_icon: FolderIcon,
    close_others: bool,
    #[skip]
    selected: Option<u32>,
    #[skip]
    choosing: Option<Friend>,
    #[skip]
    window: FolderWindow,
}

#[events]
impl Events for FriendFolders {
    fn settings_changed(&mut self) {
        FriendBar.arrange(|bar| self.arrange(bar));
    }

    fn friend_bar_clicked(&mut self, click: &FriendBarClick) {
        self.toggle(click.tab);
    }
}

impl FriendFolders {
    fn arrange(&self, bar: &mut BarPlan) {
        for folder in &self.folders {
            let tab = bar
                .tab(folder.id, &folder.name)
                .color(folder.color)
                .icon(picture_of(folder.icon).0);
            let tab = tab.holding(&folder.friends).open(folder.is_open);
            if folder.is_others {
                tab.holding_the_rest();
            }
        }
    }

    fn folder_mut(&mut self, id: u32) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|folder| folder.id == id)
    }

    fn create(&mut self, name: String, color: Color, is_others: bool) -> Option<u32> {
        if self.folders.len() >= MOST_FOLDERS {
            return None;
        }
        let id = self
            .folders
            .iter()
            .map(|folder| folder.id)
            .max()
            .unwrap_or_default()
            + 1;
        let icon = if is_others {
            FolderIcon::Folder
        } else {
            self.default_icon
        };
        self.folders.push(Folder {
            id,
            name,
            color,
            icon,
            friends: Vec::new(),
            is_open: false,
            is_others,
        });
        Some(id)
    }

    fn new_name(&self) -> String {
        if self.default_name.trim().is_empty() {
            Hotel.translate("New folder")
        } else {
            self.default_name.clone()
        }
    }

    fn move_to(&mut self, id: u32, target: u32) {
        let place = |id: u32| self.folders.iter().position(|folder| folder.id == id);
        if let (Some(from), Some(to)) = (place(id), place(target)) {
            let folder = self.folders.remove(from);
            self.folders.insert(to, folder);
        }
    }

    fn take_out(&mut self, friend: i32) {
        self.folders
            .iter_mut()
            .for_each(|folder| folder.friends.retain(|&other| other != friend));
    }

    fn put_in(&mut self, friend: i32, id: u32) {
        self.take_out(friend);
        if let Some(folder) = self.folder_mut(id).filter(|folder| !folder.is_others) {
            folder.friends.push(friend);
        }
    }

    fn row(folder: &Folder, online: usize) -> FolderRow {
        FolderRow {
            id: folder.id,
            name: folder.name.clone(),
            color: folder.color,
            icon: folder.icon,
            online,
            is_others: folder.is_others,
        }
    }

    fn toggle(&mut self, id: u32) {
        let is_open = self.folder_mut(id).is_some_and(|folder| !folder.is_open);
        for folder in &mut self.folders {
            if folder.id == id {
                folder.is_open = is_open;
            } else if is_open && self.close_others {
                folder.is_open = false;
            }
        }
    }

    fn select(&mut self, id: u32) {
        self.selected = (self.selected != Some(id)).then_some(id);
    }

    fn apply(&mut self, edit: Edit) {
        match edit {
            Edit::Select(id) => self.select(id),
            Edit::Create => {
                if let Some(id) = self.create(self.new_name(), self.default_color, false) {
                    self.selected = Some(id);
                }
            }
            Edit::Delete(id) => self.folders.retain(|folder| folder.id != id),
            Edit::Move { folder, to } => self.move_to(folder, to),
            Edit::Name(id, name) => {
                if let Some(folder) = self.folder_mut(id) {
                    folder.name = name.chars().take(LONGEST_NAME).collect();
                }
            }
            Edit::Color(id, color) => {
                if let Some(folder) = self.folder_mut(id) {
                    folder.color = color;
                }
            }
            Edit::Icon(id, icon) => {
                if let Some(folder) = self.folder_mut(id) {
                    folder.icon = icon;
                }
            }
            Edit::PutIn { friend, folder } => self.put_in(friend, folder),
            Edit::TakeOut(friend) => self.take_out(friend),
            Edit::DefaultName(name) => {
                self.default_name = name.chars().take(LONGEST_NAME).collect()
            }
            Edit::DefaultColor(color) => self.default_color = color,
            Edit::DefaultIcon(icon) => self.default_icon = icon,
            Edit::UseOthers(use_others) => {
                self.folders.retain(|folder| !folder.is_others);
                if use_others {
                    self.create(Hotel.translate("Others"), GREY, true);
                }
            }
            Edit::CloseOthers(close) => {
                self.close_others = close;
                if close {
                    let first = self.folders.iter().position(|folder| folder.is_open);
                    for (at, folder) in self.folders.iter_mut().enumerate() {
                        folder.is_open = Some(at) == first;
                    }
                }
            }
        }
    }

    fn folder_of(&self, friend: i32) -> Option<&Folder> {
        let current = self
            .folders
            .iter()
            .find(|folder| folder.friends.contains(&friend));
        current.or_else(|| self.folders.iter().find(|folder| folder.is_others))
    }

    fn friend(&self, friend: Friend) -> FriendRow {
        let current = self.folder_of(friend.id).filter(|folder| !folder.is_others);
        FriendRow {
            id: friend.id,
            name: friend.name,
            figure: friend.look.figure,
            folder: current.map(|folder| folder.id),
        }
    }

    fn contents(&self) -> Contents {
        let selected = self
            .selected
            .filter(|id| self.folders.iter().any(|folder| folder.id == *id));
        let mut everyone = Friends.all();
        everyone.sort_by_key(|friend| !friend.is_online);
        let online = |id| {
            everyone
                .iter()
                .filter(|friend| {
                    friend.is_online
                        && self
                            .folder_of(friend.id)
                            .is_some_and(|folder| folder.id == id)
                })
                .count()
        };
        let folders = self
            .folders
            .iter()
            .map(|folder| Self::row(folder, online(folder.id)));
        let folders = folders.collect();
        let friends = everyone.into_iter().map(|friend| self.friend(friend));
        Contents {
            folders,
            selected,
            friends: friends.collect(),
            default_name: self.default_name.clone(),
            default_color: self.default_color,
            default_icon: self.default_icon,
            use_others: self.folders.iter().any(|folder| folder.is_others),
            close_others: self.close_others,
        }
    }
}

#[actions]
impl FriendFolders {
    /// Creates and changes the folders of your friends.
    #[window("Friend folders", width = 520, height = 690, resizable = true)]
    #[toolbar("folders.png", "Friend folders")]
    #[command("folders")]
    #[command("carpetas")]
    fn panel(&mut self, ui: &mut Ui) {
        let contents = self.contents();
        if let Some(edit) = self.window.draw(ui, &contents) {
            self.apply(edit);
        }
    }

    #[menu(Menu::Friend, "Put in a folder", icon = "put_in_folder.png")]
    fn choose(&mut self, friend: Friend) {
        self.choosing = Some(friend).filter(|friend| {
            self.choosing
                .as_ref()
                .is_none_or(|other| other.id != friend.id)
        });
    }

    #[panel(Panel::Bottom, "Put in a folder", if self.choosing.is_some())]
    fn strip(&mut self, ui: &mut Ui) {
        let Some(friend) = self.choosing.clone() else {
            return;
        };
        let targets: Vec<_> = self
            .folders
            .iter()
            .filter(|folder| !folder.is_others)
            .map(|folder| Self::row(folder, 0))
            .collect();
        match draw_strip(ui, &self.friend(friend), &targets) {
            Some(StripTouch::Makes(edit)) => {
                if edit != Edit::Create {
                    self.choosing = None;
                }
                self.apply(edit);
            }
            Some(StripTouch::Closes) => self.choosing = None,
            None => {}
        }
    }
}

#[cfg(test)]
mod tests;
