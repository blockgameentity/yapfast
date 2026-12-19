//! User Settings' Keybinds page, and push to talk's key on Voice & Video:
//! each keybind's action, its keys (recorded by pressing them, which
//! `keybinds/record.rs` takes), whether it's on, and where keybinds work
//! as the desktop said.

use rune::{El, col, row, text};
use yapfast_core::{
    i18n::tr,
    keybinds::{Action, Binding},
};

use super::toggle_row;
use crate::{
    keybinds::Target,
    look::type_,
    view::kit::{Kind, small_button},
    window::Window,
};

/// The keys of `target` and the button that records them: what was
/// pressed so far while recording.
pub(super) fn keys_row(w: &Window, target: Target, keys: Option<String>) -> El {
    let look = &w.look;
    let recording = w
        .keybinds
        .recording
        .as_ref()
        .filter(|recording| recording.target == target);
    let key = match target {
        Target::Talk => "settings/keybind/talk".to_owned(),
        Target::Binding(id) => format!("settings/keybind/{id}"),
    };
    let shown = match recording {
        Some(recording) if recording.shown().is_empty() => tr("Press a key...").to_owned(),
        Some(recording) => recording.shown(),
        None => keys.unwrap_or_else(|| tr("No keybind set").to_owned()),
    };
    let recorded = recording.is_some();
    let label = if recorded {
        tr("Stop Recording")
    } else {
        tr("Record Keybind")
    };
    row()
        .w_full()
        .gap(10.0)
        .items_center()
        .child(
            text(shown)
                .font(type_::ROW)
                .color(if recording.is_some() {
                    look.accent
                } else {
                    look.text
                })
                .grow(1.0),
        )
        .child(small_button(
            look,
            format!("{key}/record"),
            label,
            if recorded { Kind::Primary } else { Kind::Plain },
            move |w: &mut Window| w.record((!recorded).then_some(target)),
        ))
}

pub(super) fn keybinds_page(w: &Window) -> El {
    let look = &w.look;
    let mut page = col().w_full().gap(12.0);
    if let Some(note) = w.keybinds.status.as_ref().map(|status| status.page_note())
        && !note.is_empty()
    {
        page = page.child(
            text(note)
                .font(type_::SMALL)
                .color(look.muted)
                .w_full()
                .wrap(),
        );
    }
    page = page.child(small_button(
        look,
        "settings/keybind/add",
        tr("Add a Keybind"),
        Kind::Primary,
        |w: &mut Window| {
            w.prefs.add_keybind();
        },
    ));
    for binding in w.prefs.voice.keybinds.iter().filter(|b| b.plugin.is_none()) {
        page = page.child(binding_card(w, binding));
    }
    page
}

fn binding_card(w: &Window, binding: &Binding) -> El {
    let look = &w.look;
    let id = binding.id;
    let mut actions = row().w_full().gap(6.0).flex_wrap();
    for action in Action::OFFERED {
        let chosen = binding.action == action;
        actions = actions.child(small_button(
            look,
            format!("settings/keybind/{id}/{action:?}"),
            tr(action.label()),
            if chosen { Kind::Primary } else { Kind::Plain },
            move |w: &mut Window| {
                w.prefs
                    .change_keybind(id, |binding| binding.action = action);
                w.watch_keybinds();
            },
        ));
    }
    col()
        .key(format!("settings/keybind/{id}"))
        .w_full()
        .gap(8.0)
        .padding(12.0)
        .radius(8.0)
        .fill(look.raised)
        .child(actions)
        .child(
            text(tr(binding.action.description()))
                .font(type_::SMALL)
                .color(look.muted)
                .w_full()
                .wrap(),
        )
        .child(keys_row(
            w,
            Target::Binding(id),
            binding.keys.as_ref().map(|keys| keys.name()),
        ))
        .child(toggle_row(
            w,
            &format!("settings/keybind/{id}/enabled"),
            tr("Enabled"),
            binding.enabled,
            move |w: &mut Window| {
                w.prefs
                    .change_keybind(id, |binding| binding.enabled = !binding.enabled);
                w.watch_keybinds();
            },
        ))
        .child(small_button(
            look,
            format!("settings/keybind/{id}/remove"),
            tr("Remove Keybind"),
            Kind::Plain,
            move |w: &mut Window| {
                if w.keybinds
                    .recording
                    .as_ref()
                    .is_some_and(|r| r.target == Target::Binding(id))
                {
                    w.record(None);
                }
                w.prefs.remove_keybind(id);
                w.watch_keybinds();
            },
        ))
}
