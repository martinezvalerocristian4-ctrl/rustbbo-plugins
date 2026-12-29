use plugins::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
pub enum FolderIcon {
    #[default]
    Folder,
    Lightning,
    Arrows,
    Heart,
    Star,
    Crown,
    Music,
    Diamond,
}

impl FolderIcon {
    pub const ALL: [Self; 8] = [
        Self::Folder,
        Self::Lightning,
        Self::Arrows,
        Self::Heart,
        Self::Star,
        Self::Crown,
        Self::Music,
        Self::Diamond,
    ];
}

#[derive(Debug, Clone, PartialEq)]
pub struct FolderRow {
    pub id: u32,
    pub name: String,
    pub color: Color,
    pub icon: FolderIcon,
    pub online: usize,
    /// The folder "Others", which takes by itself those without a folder. Nobody is put in it by hand.
    pub is_others: bool,
}

impl plugins::ui::Named for FolderRow {
    fn name(&self) -> std::borrow::Cow<'_, str> {
        self.name.as_str().into()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FriendRow {
    pub id: i32,
    pub name: String,
    pub figure: String,
    /// The folder they are in. None if they have no folder, or if only "Others" takes them.
    pub folder: Option<u32>,
}

/// All that the window shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Contents {
    pub folders: Vec<FolderRow>,
    pub selected: Option<u32>,
    /// All the friends, those online first.
    pub friends: Vec<FriendRow>,
    pub default_name: String,
    pub default_color: Color,
    pub default_icon: FolderIcon,
    pub use_others: bool,
    pub close_others: bool,
}

/// What the player has just asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    Select(u32),
    Create,
    Delete(u32),
    /// Puts a folder in the place of another.
    Move {
        folder: u32,
        to: u32,
    },
    Name(u32, String),
    Color(u32, Color),
    Icon(u32, FolderIcon),
    PutIn {
        friend: i32,
        folder: u32,
    },
    TakeOut(i32),
    DefaultName(String),
    DefaultColor(Color),
    DefaultIcon(FolderIcon),
    UseOthers(bool),
    CloseOthers(bool),
}
