//! The full profile over the window, and the extras on the compact card.

use std::sync::Arc;

use rune::{Key, KeyEvent, Mods, Runtime};
use yapfast_core::{
    application::ProfileView,
    chat::{Profile, ProfileFriend, ProfileGame, ProfileServer, ProfileWidget},
};

use super::{press, preview};
use crate::window::Window;

fn settle(runtime: &mut Runtime<Window>) {
    runtime.invalidate();
    for _ in 0..3 {
        runtime.frame(1.0 / 60.0);
    }
}

fn show(runtime: &mut Runtime<Window>, profile: Profile, large: bool) {
    let state = &mut runtime.state.client.app.state;
    state.preview = false;
    state.account = Some("1".into());
    state.discord_user = Some("1".into());
    state.profile = Some(Arc::new(ProfileView {
        profile,
        large,
        ..Default::default()
    }));
    settle(runtime);
}

fn person() -> Profile {
    Profile {
        id: "2".into(),
        name: "Bea".into(),
        handle: "bea".into(),
        friends: vec![ProfileFriend {
            id: "3".into(),
            name: "Cy".into(),
            avatar: None,
        }],
        servers: vec![ProfileServer {
            id: "s1".into(),
            name: "Garden".into(),
            icon: None,
            banner: None,
            members: None,
            channels: 0,
            nick: Some("Bee".into()),
        }],
        ..Default::default()
    }
}

#[test]
fn the_card_enlarges_and_the_full_profile_lists_what_is_shared() {
    let mut runtime = preview();
    show(&mut runtime, person(), false);
    assert!(runtime.find("profile/enlarge").is_some());
    assert!(runtime.find("profile/mutual-friends").is_some());
    assert!(runtime.find("profile-full").is_none());
    press(&mut runtime, "profile/enlarge");
    assert!(runtime.find("profile-full").is_some());
    assert!(
        runtime.find("profile/enlarge").is_none(),
        "the card is the modal's"
    );
    for tab in ["Activity", "Friends", "Servers"] {
        assert!(
            runtime.find(&format!("profile-full/tab/{tab}")).is_some(),
            "{tab} tab"
        );
    }
    press(&mut runtime, "profile-full/tab/Friends");
    assert!(runtime.find("profile-full/friend/3").is_some());
    press(&mut runtime, "profile-full/tab/Servers");
    assert!(runtime.find("profile-full/server/s1").is_some());
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    settle(&mut runtime);
    assert!(runtime.state.client.app.state.profile.is_none());
}

#[test]
fn an_empty_tab_has_discords_words_and_a_board_expands() {
    let mut runtime = preview();
    let mut profile = person();
    profile.friends.clear();
    profile.board_asked = true;
    profile.board_named = true;
    profile.widgets = vec![ProfileWidget {
        title: "Games I Like".into(),
        lists_games: true,
        games: (0..10)
            .map(|index| ProfileGame {
                id: index.to_string(),
                name: format!("Game {index}"),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }];
    show(&mut runtime, profile, true);
    // The board comes first once there is one.
    assert!(runtime.find("profile-full/widget/0").is_some());
    press(&mut runtime, "profile-full/widget/0");
    assert!(runtime.state.areas.profile.full.expanded.contains(&0));
    press(&mut runtime, "profile-full/tab/Friends");
    assert!(runtime.find("profile-full/empty").is_some());
}

#[test]
fn more_actions_offers_copying_the_user_id() {
    let mut runtime = preview();
    show(&mut runtime, person(), false);
    assert!(runtime.find("profile/copy-id").is_none());
    press(&mut runtime, "profile/more");
    assert!(runtime.find("profile/copy-id").is_some());
}
