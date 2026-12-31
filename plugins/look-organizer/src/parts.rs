use plugins::prelude::*;

pub const HEAD: usize = 1;
/// The tabs with clothes, in their order: what can be changed in each one, with its picture in the editor.
pub const PAGES: [&[(LookPart, &str)]; 5] = [
    &[(LookPart::Body, "")],
    &[
        (LookPart::Hair, "head_hair"),
        (LookPart::Hat, "head_hats"),
        (LookPart::HeadAccessory, "head_accessories"),
        (LookPart::Glasses, "head_eyewear"),
        (LookPart::FaceAccessory, "head_face_accessories"),
    ],
    &[
        (LookPart::Shirt, "top_shirt"),
        (LookPart::Print, "top_prints"),
        (LookPart::Jacket, "top_jacket"),
        (LookPart::ChestAccessory, "top_accessories"),
    ],
    &[(LookPart::Trousers, "bottom_trousers"), (LookPart::Shoes, "bottom_shoes"), (LookPart::Belt, "bottom_accessories")],
    &[(LookPart::Pet, "icon_misc_pets"), (LookPart::Extra, "icon_misc_misc")],
];
/// What each tab shows first.
pub const FIRSTS: [LookPart; PAGES.len()] = [LookPart::Body, LookPart::Hat, LookPart::Shirt, LookPart::Trousers, LookPart::Pet];

/// What a garment without a name of its own is called.
pub fn name_of(part: LookPart) -> &'static str {
    match part {
        LookPart::Body => "Face",
        LookPart::Hair => "Hair",
        LookPart::Hat => "Hat",
        LookPart::HeadAccessory => "Head accessory",
        LookPart::Glasses => "Glasses",
        LookPart::FaceAccessory => "Face accessory",
        LookPart::Shirt => "Shirt",
        LookPart::Print => "Print",
        LookPart::Jacket => "Jacket",
        LookPart::ChestAccessory => "Accessory",
        LookPart::Trousers => "Trousers",
        LookPart::Shoes => "Shoes",
        LookPart::Belt => "Belt",
        LookPart::Pet => "Pet",
        _ => "Extra",
    }
}

/// The look the editor begins with when the gender changes.
pub fn usual_look(gender: Gender) -> Look {
    let figure = match gender {
        Gender::Female => "hr-515-33.hd-600-1.ch-635-70.lg-716-66-62.sh-735-68",
        _ => "hr-100.hd-180-7.ch-215-66.lg-270-79.sh-305-62.ha-1002-70.wa-2007",
    };
    Look::new(figure, gender)
}

pub fn other_gender(gender: Gender) -> Gender {
    if gender == Gender::Male { Gender::Female } else { Gender::Male }
}

pub fn can_take_off(part: LookPart, gender: Gender) -> bool {
    match part {
        LookPart::Body | LookPart::Trousers => false,
        LookPart::Shirt => gender == Gender::Male,
        _ => true,
    }
}
