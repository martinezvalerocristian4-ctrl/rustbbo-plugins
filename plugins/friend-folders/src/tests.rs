use super::*;
use plugins::testing::Client;

fn with_folders(folders: &[&str]) -> FriendFolders {
    let mut plugin = FriendFolders {
        default_name: "New".into(),
        ..FriendFolders::default()
    };
    for name in folders {
        plugin.create((*name).to_owned(), GREY, false);
    }
    plugin
}

#[test]
fn opening_one_closes_the_others_only_if_asked() {
    let open_ones = |plugin: &FriendFolders| {
        plugin
            .folders
            .iter()
            .map(|folder| folder.is_open)
            .collect::<Vec<_>>()
    };
    let mut plugin = with_folders(&["Wired", "Trading"]);
    plugin.toggle(1);
    plugin.toggle(2);
    assert_eq!(open_ones(&plugin), [true, true]);
    plugin.close_others = true;
    plugin.toggle(1);
    plugin.toggle(1);
    assert_eq!(open_ones(&plugin), [true, false]);
}

#[test]
fn a_friend_is_in_only_one_folder() {
    let mut plugin = with_folders(&["Wired", "Trading"]);
    plugin.create("Others".into(), GREY, true);
    plugin.folder_mut(1).expect("it exists").friends.push(7);
    assert_eq!(
        (
            plugin.folder_of(7).map(|c| c.id),
            plugin.folder_of(8).map(|c| c.id)
        ),
        (Some(1), Some(3))
    );
    plugin.take_out(7);
    assert_eq!(plugin.folder_of(7).map(|c| c.id), Some(3));
}

#[test]
fn a_dragged_folder_takes_the_place_of_the_other() {
    let mut plugin = with_folders(&["a", "b", "c"]);
    let order = |plugin: &FriendFolders| plugin.folders.iter().map(|c| c.id).collect::<Vec<_>>();
    plugin.move_to(1, 3);
    assert_eq!(order(&plugin), [2, 3, 1]);
    plugin.move_to(1, 2);
    assert_eq!(order(&plugin), [1, 2, 3]);
    plugin.move_to(1, 9);
    plugin.move_to(9, 1);
    assert_eq!(order(&plugin), [1, 2, 3]);
}

#[test]
fn putting_in_moves_the_friend_and_never_repeats_them() {
    let mut plugin = with_folders(&["Wired", "Trading"]);
    plugin.create("Others".into(), GREY, true);
    plugin.put_in(7, 1);
    plugin.put_in(7, 2);
    plugin.put_in(7, 2);
    assert_eq!(
        plugin
            .folders
            .iter()
            .map(|c| c.friends.len())
            .collect::<Vec<_>>(),
        [0, 1, 0]
    );
    plugin.put_in(7, 3);
    assert!(plugin.folders.iter().all(|c| c.friends.is_empty()));
}

#[test]
fn the_bar_opens_and_closes_with_a_click() {
    let mut plugin = with_folders(&["Wired", "Trading"]);
    plugin.create("Others".into(), GREY, true);
    plugin.put_in(7, 1);
    let mut client = Client::with(plugin);
    client.happens(FriendBarClick { tab: 1 });
    assert!(client.plugin().folders[0].is_open);
    let bar = |is_open| {
        move |bar: &mut BarPlan| {
            let icon = || image!("icon_folder.png");
            bar.tab(1, "Wired")
                .color(GREY)
                .icon(icon())
                .holding(&[7])
                .open(is_open);
            bar.tab(2, "Trading").color(GREY).icon(icon());
            bar.tab(3, "Others")
                .color(GREY)
                .icon(icon())
                .holding_the_rest();
        }
    };
    assert!(client.did(|| FriendBar.arrange(bar(true))));
    client.forget();
    client.happens(FriendBarClick { tab: 1 });
    assert!(client.did(|| FriendBar.arrange(bar(false))));
}

#[test]
fn the_button_of_a_friend_puts_them_in_and_takes_them_out() {
    let mut client = Client::with(with_folders(&["Wired", "Trading"]));
    let alma = client.has_friend("Alma");
    for (clicked, left) in [(2, [0, 1]), (1, [1, 0]), (1, [0, 0])] {
        client.choose("Put in a folder", &alma);
        client.open(FriendFolders::STRIP).click_figure(clicked);
        assert_eq!(
            client
                .plugin()
                .folders
                .iter()
                .map(|c| c.friends.len())
                .collect::<Vec<_>>(),
            left
        );
        assert!(
            client.plugin().choosing.is_none(),
            "it closes when a folder is chosen"
        );
    }
}

#[test]
fn the_strip_closes_without_changing_anything() {
    let mut client = Client::with(with_folders(&["Wired"]));
    let alma = client.has_friend("Alma");
    client.choose("Put in a folder", &alma);
    client.choose("Put in a folder", &alma);
    assert!(
        client.plugin().choosing.is_none(),
        "another click on the button closes it"
    );
    client.choose("Put in a folder", &alma);
    client.open(FriendFolders::STRIP).click("Cancel");
    assert!(client.plugin().choosing.is_none() && client.plugin().folders[0].friends.is_empty());
}

#[test]
fn the_window_has_a_command_in_each_language() {
    let mut client = Client::with(with_folders(&[]));
    // A command that the plugin does not have panics.
    client.command(":folders");
    client.command(":carpetas");
}
