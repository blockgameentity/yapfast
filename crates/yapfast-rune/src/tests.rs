//! The window run headless on the core's preview: Rune's `Runtime` lays it
//! out and takes pointer and key input as a person's, with no display.

use std::sync::Arc;

use rune::{App, AppSpec, Env, Key, KeyEvent, Mods, Runtime};
use yapfast_core::{application::Action, runtime::BackgroundRuntime};

use crate::{client::Client, view, window::Window};

fn preview() -> Runtime<Window> {
    let mut runtime = signed_out();
    press(&mut runtime, "signin/preview");
    runtime
}

fn signed_out() -> Runtime<Window> {
    let runtime = Arc::new(BackgroundRuntime::new().expect("a Tokio runtime"));
    let root = std::env::temp_dir().join("yapfast-rune-tests");
    let client = Client::new(runtime, root);
    let mut spec = AppSpec::without_init("Yapfast", crate::SIZE, view::view);
    spec.setup = Some(Window::setup);
    spec.poll = Some(Window::poll);
    let mut runtime = App::new(spec)
        .init(move || Window::new(client))
        .headless_runtime(
            crate::SIZE,
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
    runtime.frame(0.0);
    runtime
}

fn press(runtime: &mut Runtime<Window>, key: &str) {
    let (x, y) = runtime
        .find(key)
        .unwrap_or_else(|| panic!("no element {key}"));
    runtime.pointer_down(x, y);
    runtime.pointer_up(x, y);
    runtime.frame(1.0 / 60.0);
}

#[test]
fn the_preview_opens_on_a_conversation() {
    let runtime = preview();
    assert!(runtime.state.client.state().selected.is_some());
    assert!(runtime.find("preview/banner").is_some());
    assert!(runtime.find("composer").is_some(), "the composer shows");
}

#[test]
fn sending_empties_the_composer_and_adds_the_message() {
    let mut runtime = preview();
    let before = runtime.state.client.state().messages.len();
    press(&mut runtime, "composer");
    for letter in "Hello from Rune".chars() {
        runtime.key(KeyEvent {
            key: Key::Text(letter.to_string()),
            mods: Mods::default(),
        });
        runtime.frame(1.0 / 60.0);
    }
    assert_eq!(runtime.state.client.state().draft(), "Hello from Rune");
    runtime.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    for _ in 0..3 {
        runtime.frame(1.0 / 60.0);
    }
    let state = runtime.state.client.state();
    assert_eq!(state.messages.len(), before + 1, "the message is sent");
    assert_eq!(
        state.messages.last().map(|m| m.body.as_str()),
        Some("Hello from Rune")
    );
    assert_eq!(state.draft(), "", "the draft goes with it");
    assert_eq!(runtime.state.composer.text, "", "and the composer is empty");
}

#[test]
fn another_room_shows_its_own_draft() {
    let mut runtime = preview();
    press(&mut runtime, "composer");
    runtime.paste("kept here");
    runtime.frame(1.0 / 60.0);
    let state = runtime.state.client.state();
    let first = state.selected.clone().expect("a room is open");
    let other = state
        .rooms
        .iter()
        .find(|room| room.id != first && !room.voice)
        .map(|room| room.id.clone())
        .expect("another room");
    runtime.state.dispatch(Action::SelectRoom(other));
    runtime.frame(1.0 / 60.0);
    assert_eq!(
        runtime.state.composer.text, "",
        "the other room's draft is empty"
    );
    runtime.state.dispatch(Action::SelectRoom(first));
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.composer.text, "kept here");
}

#[test]
fn entering_preview_discards_the_pasted_token() {
    let mut runtime = signed_out();
    press(&mut runtime, "signin/token");
    runtime.paste("test-only");
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.token.text, "test-only");
    press(&mut runtime, "signin/preview");
    assert!(runtime.state.token.text.is_empty());
    assert!(runtime.find("preview/banner").is_some());
}

#[test]
fn an_attachment_stays_covered_until_pressed_and_is_covered_again_on_room_change() {
    use yapfast_core::chat::Attachment;
    let mut runtime = preview();
    let state = &mut runtime.state.client.app.state;
    let other = state
        .rooms
        .iter()
        .find(|room| !room.voice && Some(&room.id) != state.selected.as_ref())
        .unwrap()
        .id
        .clone();
    let message = Arc::make_mut(Arc::make_mut(&mut state.messages).last_mut().unwrap());
    let key = format!("spoiler/{}/0", message.item);
    message.attachments.push(Attachment {
        name: "hidden.png".into(),
        size: None,
        image: true,
        dimensions: None,
        preview: None,
        preview_failed: false,
        placement: Default::default(),
        from_embed: false,
        spoiler: true,
        video: false,
        audio: false,
        gif: None,
        url: None,
        description: None,
    });
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
    press(&mut runtime, &key);
    assert!(runtime.state.revealed.contains(&key));
    assert!(runtime.find(&key).is_none());
    runtime.state.dispatch(Action::SelectRoom(other));
    runtime.frame(1.0 / 60.0);
    assert!(runtime.state.revealed.is_empty());
}

#[test]
fn text_spoilers_are_revealed_only_for_the_clicked_message() {
    let mut runtime = preview();
    let messages = Arc::make_mut(&mut runtime.state.client.app.state.messages);
    let mut keys = Vec::new();
    for message in messages.iter_mut().take(2) {
        let message = Arc::make_mut(message);
        message.spoilers = true;
        message.body = "Try ||one|| and ||two||".into();
        keys.push(format!("text-spoiler/{}", message.item));
    }
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
    press(&mut runtime, &keys[0]);
    assert!(runtime.find(&keys[0]).is_none());
    assert!(runtime.find(&keys[1]).is_some());
}
