//! The list of clothes that GitHub updates every night, for those that came after this plugin.

use plugins::prelude::*;

pub const ADDRESS: &str = "https://raw.githubusercontent.com/martinezvalerocristian4-ctrl/habbo-clothes-list/main/clothes.txt";
const TAG: &str = "clothes";
const FILE: &str = "clothes.txt";
const DAY: i64 = 24 * 60 * 60;

/// What came the last time, if any.
pub fn kept() -> Option<String> {
    Storage.read_bytes(FILE).and_then(|bytes| String::from_utf8(bytes).ok())
}

/// Asks for the list when that of the last time is older than a day.
pub fn ask(came: i64) -> bool {
    let is_old = !(0..DAY).contains(&(Clock.seconds() - came));
    if is_old {
        Web.request(&Request::get(ADDRESS).tag(TAG));
    }
    is_old
}

/// The list, when this is its answer and it came well.
pub fn answered(reply: &WebReply) -> Option<&str> {
    std::str::from_utf8(&reply.body).ok().filter(|_| reply.tag == TAG && reply.is_fine())
}

pub fn keep(list: &str) {
    Storage.write_bytes(FILE, list.as_bytes());
}
