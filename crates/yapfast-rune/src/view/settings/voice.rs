//! User Settings' Voice & Video and Advanced pages.

use rune::{El, col, row, text};
use yapfast_core::{application::Action, i18n::tr, voice};

use super::{keybinds::keys_row, toggle_row};
use crate::{keybinds::Target, look::type_, window::Window};

pub(super) fn voice_page(w: &Window) -> El {
    let look = &w.look;
    let voice = &w.client.state().voice;

    let device_list = |title: &str,
                       prefix: &str,
                       devices: &[voice::Device],
                       chosen: Option<&str>,
                       pick: fn(String) -> voice::Command| {
        let mut group = col()
            .w_full()
            .gap(4.0)
            .child(text(title).font(type_::HEADING).color(look.muted));
        if devices.is_empty() {
            group = group.child(
                text(tr("Default"))
                    .font(type_::ROW)
                    .color(look.secondary)
                    .padding(8.0),
            );
        } else {
            for dev in devices {
                let active = chosen == Some(dev.id.as_str());
                let id = dev.id.clone();
                group = group.child(
                    row()
                        .key(format!("settings/{prefix}/{}", dev.id))
                        .role("button")
                        .label(&dev.name)
                        .focusable(true)
                        .w_full()
                        .px(10.0)
                        .py(8.0)
                        .items_center()
                        .radius(6.0)
                        .fill(if active { look.active } else { look.raised })
                        .hover(look.hover)
                        .on_press(move |w: &mut Window| w.dispatch(Action::Voice(pick(id.clone()))))
                        .child(text(&dev.name).font(type_::ROW).color(look.text).truncate()),
                );
            }
        }
        group
    };

    col()
        .w_full()
        .gap(14.0)
        .child(toggle_row(
            w,
            "settings/unmute-on-join",
            "Join calls unmuted",
            w.prefs.unmute_on_join,
            |w| {
                let next = !w.prefs.unmute_on_join;
                w.prefs.set_unmute_on_join(next);
            },
        ))
        .child(toggle_row(
            w,
            "settings/deafen-on-join",
            "Join calls deafened",
            w.prefs.deafen_on_join,
            |w| {
                let next = !w.prefs.deafen_on_join;
                w.prefs.set_deafen_on_join(next);
            },
        ))
        .child(input_mode(w))
        .child(device_list(
            "Input Device",
            "mic",
            &voice.microphones,
            voice.microphone.as_deref(),
            voice::Command::Microphone,
        ))
        .child(device_list(
            "Output Device",
            "speaker",
            &voice.speakers,
            voice.speaker.as_deref(),
            voice::Command::Speaker,
        ))
        .child(device_list(
            "Camera",
            "camera",
            &voice.cameras,
            voice.camera.as_deref(),
            voice::Command::Camera,
        ))
        .child(crate::view::call_video::camera_preview_card(w))
        .child(row().child(crate::view::kit::small_button(
            look,
            "settings/refresh-devices",
            tr("Refresh"),
            crate::view::kit::Kind::Plain,
            |w| w.dispatch(Action::Voice(voice::Command::Devices)),
        )))
}

/// Input Mode: push to talk, with its keys and where it works as the
/// desktop said, or voice activity.
fn input_mode(w: &Window) -> El {
    let look = &w.look;
    let talking = w.prefs.voice.push_to_talk();
    let mut part = col().w_full().gap(6.0).child(toggle_row(
        w,
        "settings/push-to-talk",
        tr("Push to Talk"),
        talking,
        |w| {
            let on = !w.prefs.voice.push_to_talk();
            w.prefs.set_push_to_talk(on);
            w.watch_keybinds();
        },
    ));
    if talking {
        let keys = w
            .prefs
            .voice
            .push_to_talk_key
            .as_ref()
            .map(|keys| keys.name());
        part = part.child(keys_row(w, Target::Talk, keys));
        let note = w.keybinds.talk_note();
        if !note.is_empty() {
            part = part.child(
                text(note)
                    .font(type_::SMALL)
                    .color(look.muted)
                    .w_full()
                    .wrap(),
            );
        }
    }
    part
}

pub(super) fn advanced_page(w: &Window) -> El {
    let look = &w.look;
    let gpu_setting = !w.prefs.software_rendering;
    let renderer_note = if gpu_setting == w.gpu {
        if w.gpu {
            tr("Yapfast draws with the GPU, and with the CPU if no GPU starts.")
        } else {
            tr("Yapfast draws with the CPU.")
        }
    } else {
        tr("Takes effect when Yapfast starts again.")
    };
    col()
        .w_full()
        .gap(12.0)
        .child(toggle_row(
            w,
            "settings/gpu-rendering",
            tr("Render with the GPU"),
            gpu_setting,
            |w| {
                let software = !w.prefs.software_rendering;
                w.prefs.set_software_rendering(software);
            },
        ))
        .child(
            text(renderer_note)
                .font(type_::SMALL)
                .color(look.muted)
                .w_full()
                .wrap(),
        )
        .child(toggle_row(
            w,
            "settings/developer-mode",
            tr("Developer Mode"),
            w.prefs.developer_mode,
            |w| {
                let next = !w.prefs.developer_mode;
                w.prefs.set_developer_mode(next);
            },
        ))
        .child(
            text(format!("Yapfast (Rune) v{}", env!("CARGO_PKG_VERSION")))
                .font(type_::SMALL)
                .color(look.muted),
        )
}
