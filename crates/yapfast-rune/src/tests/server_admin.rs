//! Headless tests for the sidebar's server extras: the DM filter, the
//! boosts dialog and the rows' empty notes.

use rune::{Key, KeyEvent, Mods};
use yapfast_core::application::Navigation;

use super::{press, preview};

fn open_first_server(runtime: &mut rune::Runtime<crate::window::Window>) {
    let id = runtime
        .state
        .client
        .state()
        .servers
        .first()
        .expect("the preview has a server")
        .id
        .clone();
    runtime.state.client.app.state.navigation = Navigation::Server(id);
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
}

#[test]
fn the_boosts_dialog_opens_and_closes() {
    let mut runtime = preview();
    open_first_server(&mut runtime);
    assert!(runtime.find("boosts/dialog").is_none());
    runtime.state.areas.server_admin.boosts_open = true;
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
    assert!(runtime.find("boosts/dialog").is_some());
    press(&mut runtime, "boosts/close");
    assert!(runtime.find("boosts/dialog").is_none());

    runtime.state.areas.server_admin.boosts_open = true;
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.frame(1.0 / 60.0);
    assert!(runtime.find("boosts/dialog").is_none());
}

#[test]
fn the_dm_filter_narrows_the_rows_and_says_when_none_match() {
    let mut runtime = preview();
    runtime.state.client.app.state.navigation = Navigation::DirectMessages;
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
    assert!(runtime.find("sidebar/filter").is_some());
    press(&mut runtime, "sidebar/filter");
    for ch in "no such conversation".chars() {
        runtime.key(KeyEvent {
            key: Key::Text(ch.to_string()),
            mods: Mods::default(),
        });
    }
    runtime.frame(1.0 / 60.0);
    runtime.frame(1.0 / 60.0);
    assert!(
        runtime
            .state
            .lists
            .rows
            .iter()
            .any(|row| matches!(row, crate::lists::Row::Empty(_)))
    );
}
