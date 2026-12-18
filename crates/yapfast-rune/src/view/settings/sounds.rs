//! User Settings' Sounds and Streamer Mode pages.

use rune::{El, col, row, text};
use yapfast_core::{
    i18n::tr,
    sounds::{Sound, SoundSet},
};

use super::toggle_row;
use crate::{
    look::type_,
    view::kit::{Kind, small_button},
    window::Window,
};

fn sound_set_label(set: SoundSet) -> &'static str {
    match set {
        SoundSet::NewKalimba => "Kalimba",
        SoundSet::Felt => "Felt",
        SoundSet::Marimba => "Marimba",
        SoundSet::Rhodes => "Rhodes",
        SoundSet::Glow => "Glow",
        SoundSet::Flute => "Flute",
    }
}

fn sound_set_key(set: SoundSet) -> &'static str {
    match set {
        SoundSet::NewKalimba => "new_kalimba",
        SoundSet::Felt => "felt",
        SoundSet::Marimba => "marimba",
        SoundSet::Rhodes => "rhodes",
        SoundSet::Glow => "glow",
        SoundSet::Flute => "flute",
    }
}

fn sound_label(sound: Sound) -> &'static str {
    match sound {
        Sound::Join => "Join",
        Sound::Leave => "Leave",
        Sound::Mute => "Mute",
        Sound::Unmute => "Unmute",
        Sound::Deafen => "Deafen",
        Sound::Undeafen => "Undeafen",
        Sound::Message => "Message",
        Sound::Mention => "Mention",
        Sound::ViewerJoin => "Viewer join",
        Sound::ViewerLeave => "Viewer leave",
        Sound::StreamStart => "Stream start",
        Sound::StreamStop => "Stream stop",
        Sound::PttActivate => "Push to talk on",
        Sound::PttDeactivate => "Push to talk off",
    }
}

fn sound_key(sound: Sound) -> &'static str {
    match sound {
        Sound::Join => "join",
        Sound::Leave => "leave",
        Sound::Mute => "mute",
        Sound::Unmute => "unmute",
        Sound::Deafen => "deafen",
        Sound::Undeafen => "undeafen",
        Sound::Message => "message",
        Sound::Mention => "mention",
        Sound::ViewerJoin => "viewer_join",
        Sound::ViewerLeave => "viewer_leave",
        Sound::StreamStart => "stream_start",
        Sound::StreamStop => "stream_stop",
        Sound::PttActivate => "ptt_activate",
        Sound::PttDeactivate => "ptt_deactivate",
    }
}

pub(super) fn sounds_page(w: &Window) -> El {
    let look = &w.look;
    let prefs = &w.prefs.sounds;
    let master = prefs.sound_volume.unwrap_or(100);

    let mut sets = row().w_full().gap(6.0);
    for set in SoundSet::ALL {
        let active = prefs.sound_set == set;
        sets = sets.child(small_button(
            look,
            format!("settings/sound-set/{}", sound_set_key(set)),
            sound_set_label(set),
            if active { Kind::Primary } else { Kind::Plain },
            move |w| {
                w.prefs.set_sound_set(set);
                w.play(Sound::Message, 1.0);
            },
        ));
    }

    let down = master.saturating_sub(10);
    let up = master.saturating_add(10).min(100);
    let volume_row = row()
        .w_full()
        .px(12.0)
        .py(10.0)
        .gap(10.0)
        .items_center()
        .radius(8.0)
        .fill(look.raised)
        .child(
            text(tr("Sound volume"))
                .font(type_::ROW)
                .color(look.text)
                .grow(1.0),
        )
        .child(
            small_button(
                look,
                "settings/sound-volume-down",
                "−",
                Kind::Plain,
                move |w| {
                    w.prefs.set_sound_volume(down);
                    w.play(Sound::Message, 1.0);
                },
            )
            .label(tr("Volume down")),
        )
        .child(
            text(format!("{master}%"))
                .key("settings/sound-volume-label")
                .font(type_::ROW)
                .color(look.secondary),
        )
        .child(
            small_button(
                look,
                "settings/sound-volume-up",
                "+",
                Kind::Plain,
                move |w| {
                    w.prefs.set_sound_volume(up);
                    w.play(Sound::Message, 1.0);
                },
            )
            .label(tr("Volume up")),
        );

    let mut page = col()
        .w_full()
        .gap(12.0)
        .child(text(tr("Sound set")).font(type_::HEADING).color(look.muted))
        .child(sets)
        .child(volume_row)
        .child(toggle_row(
            w,
            "settings/custom-sound-set",
            tr("Use custom sound set"),
            prefs.custom_sound_set,
            |w| {
                let on = !w.prefs.sounds.custom_sound_set;
                w.prefs.set_custom_sound_set(on);
            },
        ))
        .child(toggle_row(
            w,
            "settings/adjust-each-sound",
            tr("Adjust each sound separately"),
            prefs.adjust_each_sound,
            |w| {
                let on = !w.prefs.sounds.adjust_each_sound;
                w.prefs.set_adjust_each_sound(on);
            },
        ));

    if let Some(error) = &w.around.custom_sound_error {
        page = page.child(
            text(error.as_str())
                .key("settings/custom-sound-error")
                .font(type_::SMALL)
                .color(look.danger)
                .w_full()
                .wrap(),
        );
    }

    if prefs.adjust_each_sound || prefs.custom_sound_set {
        let mut list = col().w_full().gap(6.0);
        for sound in Sound::ALL {
            let level = prefs.each_sound.get(&sound).copied().unwrap_or(100);
            let s_key = sound_key(sound);
            let down = level.saturating_sub(10);
            let up = level.saturating_add(10).min(100);
            let slot = yapfast_core::themes::media::SoundSlot::of_sound(sound);
            let has_file = w.around.custom_sounds.contains_key(&slot);
            let use_file = prefs.custom_choice(slot) == crate::custom_sounds::Choice::File;
            let mut item = row()
                .key(format!("settings/sound/{s_key}"))
                .w_full()
                .px(12.0)
                .py(8.0)
                .gap(8.0)
                .items_center()
                .radius(6.0)
                .fill(look.raised)
                .child(
                    text(sound_label(sound))
                        .font(type_::ROW)
                        .color(look.text)
                        .grow(1.0),
                )
                .child(small_button(
                    look,
                    format!("settings/sound-play/{s_key}"),
                    "▶",
                    Kind::Plain,
                    move |w| w.play(sound, 1.0),
                ));

            if prefs.custom_sound_set {
                if has_file {
                    item = item
                        .child(small_button(
                            look,
                            format!("settings/sound-mode/{s_key}"),
                            if use_file {
                                tr("Custom")
                            } else {
                                tr("Default")
                            },
                            if use_file { Kind::Primary } else { Kind::Plain },
                            move |w| {
                                let next = if w.prefs.sounds.custom_choice(slot)
                                    == crate::custom_sounds::Choice::File
                                {
                                    crate::custom_sounds::Choice::Default
                                } else {
                                    crate::custom_sounds::Choice::File
                                };
                                w.prefs.set_custom_sound_choice(slot, next);
                                w.play(sound, 1.0);
                            },
                        ))
                        .child(small_button(
                            look,
                            format!("settings/sound-remove/{s_key}"),
                            tr("Remove"),
                            Kind::Plain,
                            move |w| w.remove_custom_sound(slot),
                        ));
                }
                item = item.child(small_button(
                    look,
                    format!("settings/sound-upload/{s_key}"),
                    tr("Choose file"),
                    Kind::Plain,
                    move |w| {
                        let runtime = w.client.runtime().clone();
                        let root = w.client.root().to_path_buf();
                        w.pump.pick_custom_sound(&runtime, root, slot);
                    },
                ));
            }

            if prefs.adjust_each_sound {
                item = item
                    .child(small_button(
                        look,
                        format!("settings/sound-down/{s_key}"),
                        "−",
                        Kind::Plain,
                        move |w| {
                            w.prefs.set_each_sound(sound, down);
                            w.play(sound, 1.0);
                        },
                    ))
                    .child(
                        text(format!("{level}%"))
                            .font(type_::SMALL)
                            .color(look.secondary),
                    )
                    .child(small_button(
                        look,
                        format!("settings/sound-up/{s_key}"),
                        "+",
                        Kind::Plain,
                        move |w| {
                            w.prefs.set_each_sound(sound, up);
                            w.play(sound, 1.0);
                        },
                    ));
            }
            list = list.child(item);
        }
        page = page.child(list);
    }
    page
}

pub(super) fn streamer_page(w: &Window) -> El {
    let s = &w.prefs.streamer;
    let sharing = w.client.state().voice.sharing.is_some();
    let active = s.active(sharing);

    let mut page = col()
        .w_full()
        .gap(12.0)
        .child(toggle_row(
            w,
            "settings/streamer-on",
            tr("Enable Streamer Mode"),
            s.on,
            |w| {
                let on = !w.prefs.streamer.on;
                w.prefs.set_streamer_on(on);
            },
        ))
        .child(toggle_row(
            w,
            "settings/streamer-while-sharing",
            tr("Turn on automatically while sharing screen"),
            s.while_sharing,
            |w| {
                let on = !w.prefs.streamer.while_sharing;
                w.prefs.set_streamer_while_sharing(on);
            },
        ))
        .child(toggle_row(
            w,
            "settings/streamer-silence-sounds",
            tr("Disable sounds"),
            s.silence_sounds,
            |w| {
                let on = !w.prefs.streamer.silence_sounds;
                w.prefs.set_streamer_silence_sounds(on);
            },
        ))
        .child(toggle_row(
            w,
            "settings/streamer-silence-notifications",
            tr("Disable notifications"),
            s.silence_notifications,
            |w| {
                let on = !w.prefs.streamer.silence_notifications;
                w.prefs.set_streamer_silence_notifications(on);
            },
        ));

    if active {
        page = page.child(
            text(tr("Streamer Mode is currently active."))
                .key("settings/streamer-active")
                .font(type_::SMALL)
                .color(w.look.accent)
                .w_full()
                .wrap(),
        );
    }
    page
}
