//! Voice & calls views: sidebar voice dock, active voice stage / DM call strip,
//! incoming call banner, and switch-voice confirmation modal.

use rune::{El, ScrollSpec, col, el, row, text};
use yapfast_core::{
    application::Action,
    chat::ChatRoom,
    i18n::tr,
    voice::{self, CameraPhase, Phase},
};

use super::kit::{Kind, avatar, button, line, small_button};
use crate::{
    look::{rgb, type_},
    window::Window,
};

fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Disconnected => "Disconnected",
        Phase::Joining => "Joining...",
        Phase::Connected => "Voice Connected",
        Phase::Reconnecting => "Reconnecting...",
        Phase::Leaving => "Leaving...",
    }
}

/// Sidebar dock rendered above the account bar while connected to a call or
/// when a voice error is present.
pub fn dock(w: &Window) -> Option<El> {
    let look = &w.look;
    let voice = &w.client.state().voice;
    if !voice.active() && voice.error.is_none() {
        return None;
    }

    let mut box_el = col()
        .key("voice/dock")
        .w_full()
        .px(8.0)
        .py(8.0)
        .gap(6.0)
        .fill(look.rail);

    if let Some(error) = &voice.error {
        box_el = box_el.child(
            row()
                .key("voice/error")
                .w_full()
                .px(8.0)
                .py(6.0)
                .gap(6.0)
                .items_center()
                .radius(6.0)
                .fill(look.danger.alpha(0.2))
                .child(
                    text(error)
                        .font(type_::SMALL)
                        .color(look.danger)
                        .grow(1.0)
                        .wrap(),
                )
                .child(small_button(
                    look,
                    "voice/dismiss-error",
                    tr("Close"),
                    Kind::Plain,
                    |w| w.dispatch(Action::DismissVoiceError),
                )),
        );
    }

    if voice.active() {
        let status_color = match voice.phase {
            Phase::Connected => rgb(0x43b581),
            Phase::Joining | Phase::Reconnecting => rgb(0xfaa61a),
            Phase::Leaving | Phase::Disconnected => look.muted,
        };
        let room_id = voice.room.clone();
        let mut info = col()
            .grow(1.0)
            .min_w(0.0)
            .child(
                text(phase_label(voice.phase))
                    .font(type_::HEADING)
                    .color(status_color)
                    .truncate(),
            )
            .child(
                text(&voice.name)
                    .font(type_::SMALL)
                    .color(look.secondary)
                    .truncate(),
            );
        if room_id.is_some() {
            info = info
                .key("voice/dock-room")
                .role("button")
                .label(&voice.name)
                .focusable(true)
                .on_press(|w: &mut Window| w.dispatch(Action::GoToCall));
        }
        let muted = voice.muted;
        let deafened = voice.deafened;
        let cam_on = voice.camera_phase != CameraPhase::Off;
        box_el = box_el
            .child(
                row()
                    .w_full()
                    .gap(6.0)
                    .items_center()
                    .child(info)
                    .child(small_button(
                        look,
                        "voice/leave",
                        tr("Disconnect"),
                        Kind::Plain,
                        |w| w.dispatch(Action::Voice(voice::Command::Leave)),
                    )),
            )
            .child(
                row()
                    .w_full()
                    .gap(4.0)
                    .child(small_button(
                        look,
                        "voice/mute",
                        if muted { tr("Unmute") } else { tr("Mute") },
                        if muted { Kind::Primary } else { Kind::Plain },
                        move |w| w.dispatch(Action::Voice(voice::Command::Mute(!muted))),
                    ))
                    .child(small_button(
                        look,
                        "voice/deafen",
                        if deafened {
                            tr("Undeafen")
                        } else {
                            tr("Deafen")
                        },
                        if deafened { Kind::Primary } else { Kind::Plain },
                        move |w| w.dispatch(Action::Voice(voice::Command::Deafen(!deafened))),
                    ))
                    .child(small_button(
                        look,
                        "voice/camera",
                        if cam_on { "Cam Off" } else { "Cam" },
                        if cam_on { Kind::Primary } else { Kind::Plain },
                        move |w| w.dispatch(Action::Voice(voice::Command::Video(!cam_on))),
                    )),
            );
    }

    if let Some(extra) = crate::plugins::plugin_voice_panel(w) {
        box_el = box_el.child(extra);
    }

    Some(col().w_full().child(line(look)).child(box_el))
}

/// Top banner shown whenever a Discord DM call is ringing this account.
pub fn incoming_banner(w: &Window) -> Option<El> {
    let look = &w.look;
    let room = w.client.state().rooms.iter().find(|r| r.incoming)?;
    let accept_id = room.id.clone();
    let decline_id = room.id.clone();
    Some(
        row()
            .key("voice/incoming")
            .w_full()
            .px(16.0)
            .py(10.0)
            .gap(10.0)
            .items_center()
            .fill(look.accent.alpha(0.2))
            .child(
                text(format!("{} — {}", tr("Incoming call"), room.name))
                    .font(type_::NAME)
                    .color(look.text)
                    .grow(1.0)
                    .truncate(),
            )
            .child(small_button(
                look,
                "voice/incoming-accept",
                tr("Accept"),
                Kind::Primary,
                move |w| w.dispatch(Action::AcceptCall(accept_id.clone())),
            ))
            .child(small_button(
                look,
                "voice/incoming-decline",
                tr("Decline"),
                Kind::Plain,
                move |w| w.dispatch(Action::DeclineCall(decline_id.clone())),
            )),
    )
}

/// Main-area voice channel stage (participants + call controls).
pub fn stage(w: &Window, room: &ChatRoom) -> El {
    let look = &w.look;
    let state = w.client.state();
    let voice = &state.voice;
    let in_here = voice.active() && voice.room.as_deref() == Some(room.id.as_str());

    let mut tiles = col().w_full().gap(8.0);
    if in_here {
        if let Some(media) = super::call_video::media_section(w) {
            tiles = tiles.child(media);
        }
        if voice.participants.is_empty() {
            tiles = tiles.child(
                text(phase_label(voice.phase))
                    .font(type_::ROW)
                    .color(look.muted),
            );
        } else {
            for person in &voice.participants {
                let watching = voice.watching.iter().any(|s| s.user == person.id);
                tiles = tiles.child(participant_row(
                    w,
                    ParticipantTile {
                        id: &person.id,
                        name: &person.user,
                        avatar_url: person.avatar.as_deref(),
                        speaking: person.speaking,
                        muted: person.muted || person.server_muted || person.speaking_blocked,
                        deafened: person.deafened || person.server_deafened,
                        streaming: person.streaming,
                        can_watch: person.streaming && !person.local && !watching,
                    },
                ));
            }
        }
    } else if room.people.is_empty() {
        tiles = tiles.child(
            text("No one is currently in voice.")
                .font(type_::ROW)
                .color(look.muted),
        );
    } else {
        for person in &room.people {
            tiles = tiles.child(participant_row(
                w,
                ParticipantTile {
                    id: &person.id,
                    name: &person.name,
                    avatar_url: person.avatar.as_deref(),
                    speaking: false,
                    muted: person.muted || person.server_muted || person.speaking_blocked,
                    deafened: person.deafened || person.server_deafened,
                    streaming: person.streaming,
                    can_watch: false,
                },
            ));
        }
    }

    let mut controls = row().w_full().justify_center().gap(10.0).py(16.0);
    if in_here {
        let muted = voice.muted;
        let deafened = voice.deafened;
        let cam_on = voice.camera_phase != CameraPhase::Off;
        let sharing = voice.sharing.is_some();
        controls = controls
            .child(button(
                look,
                "stage/mute",
                if muted { tr("Unmute") } else { tr("Mute") },
                if muted { Kind::Primary } else { Kind::Plain },
                Some(if muted { unmute_action } else { mute_action }),
            ))
            .child(button(
                look,
                "stage/deafen",
                if deafened {
                    tr("Undeafen")
                } else {
                    tr("Deafen")
                },
                if deafened { Kind::Primary } else { Kind::Plain },
                Some(if deafened {
                    undeafen_action
                } else {
                    deafen_action
                }),
            ))
            .child(small_button(
                look,
                "stage/camera",
                if cam_on { "Camera Off" } else { "Camera" },
                if cam_on { Kind::Primary } else { Kind::Plain },
                move |w| w.dispatch(Action::Voice(voice::Command::Video(!cam_on))),
            ))
            .child(small_button(
                look,
                "stage/share",
                if sharing {
                    "Stop Sharing"
                } else {
                    "Share Screen"
                },
                if sharing { Kind::Primary } else { Kind::Plain },
                move |w| {
                    let cmd = if sharing {
                        voice::Command::StopLive
                    } else {
                        super::call_video::go_live_command()
                    };
                    w.dispatch(Action::Voice(cmd));
                },
            ))
            .child(
                button(
                    look,
                    "stage/leave",
                    tr("Disconnect"),
                    Kind::Plain,
                    Some(|w| w.dispatch(Action::Voice(voice::Command::Leave))),
                )
                .fill(look.danger),
            );
        if let Some(extra) = crate::plugins::plugin_call_actions(w) {
            controls = controls.child(extra);
        }
    } else if state.can_join_voice(&room.id) {
        let join_id = room.id.clone();
        controls = controls.child(small_button(
            look,
            "stage/join",
            tr("Join Voice"),
            Kind::Primary,
            move |w| w.dispatch(Action::RequestJoinVoice(join_id.clone())),
        ));
    }

    col()
        .key("voice/stage")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(look.chat)
        .child(
            col()
                .key("voice/participants")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .padding(20.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(tiles),
        )
        .child(line(look))
        .child(controls)
}

struct ParticipantTile<'a> {
    id: &'a str,
    name: &'a str,
    avatar_url: Option<&'a str>,
    speaking: bool,
    muted: bool,
    deafened: bool,
    streaming: bool,
    can_watch: bool,
}

fn participant_row(w: &Window, p: ParticipantTile<'_>) -> El {
    let look = &w.look;
    let mut badges = row().gap(6.0).items_center();
    if p.speaking {
        badges = badges.child(
            el().px(6.0)
                .py(2.0)
                .radius(4.0)
                .fill(rgb(0x43b581))
                .child(text("Speaking").font(type_::SMALL).color(look.on_accent)),
        );
    }
    if p.streaming {
        badges = badges.child(
            el().px(6.0)
                .py(2.0)
                .radius(4.0)
                .fill(look.danger)
                .child(text(tr("LIVE")).font(type_::SMALL).color(look.on_danger)),
        );
    }
    if p.can_watch {
        let id = p.id.to_owned();
        badges = badges.child(small_button(
            look,
            format!("voice/watch/{}", p.id),
            tr("Watch"),
            Kind::Primary,
            move |w| w.dispatch(Action::Voice(voice::Command::Watch(id.clone()))),
        ));
    }
    if p.muted {
        badges = badges.child(text(tr("Mute")).font(type_::SMALL).color(look.danger));
    }
    if p.deafened {
        badges = badges.child(text(tr("Deafen")).font(type_::SMALL).color(look.danger));
    }
    row()
        .key(format!("voice/person/{}", p.id))
        .w_full()
        .px(12.0)
        .py(10.0)
        .gap(10.0)
        .items_center()
        .radius(8.0)
        .fill(if p.speaking {
            rgb(0x43b581).alpha(0.18)
        } else {
            look.raised
        })
        .child(avatar(w, p.avatar_url, p.name, 36.0, None, look.raised))
        .child(
            text(p.name)
                .font(type_::NAME)
                .color(look.text)
                .grow(1.0)
                .truncate(),
        )
        .child(badges)
}

/// Modal asking for confirmation when switching from an active call to another.
pub fn switch_modal(w: &Window, target_id: &str) -> El {
    let look = &w.look;
    let target_name = w
        .client
        .state()
        .rooms
        .iter()
        .find(|r| r.id == target_id)
        .map(|r| r.name.as_str())
        .unwrap_or(target_id);
    let modal = col()
        .key("voice/switch-modal")
        .w(400.0)
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(look.sidebar)
        .child(
            text(format!("{} — {target_name}", tr("Switch")))
                .font(type_::TITLE)
                .color(look.text)
                .wrap(),
        )
        .child(
            text("You're already in another call. Leave it and join this one?")
                .font(type_::ROW)
                .color(look.secondary)
                .wrap(),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(button(
                    look,
                    "voice/switch-cancel",
                    tr("Cancel"),
                    Kind::Plain,
                    Some(|w| w.dispatch(Action::CancelVoiceSwitch)),
                ))
                .child(button(
                    look,
                    "voice/switch-confirm",
                    tr("Switch"),
                    Kind::Primary,
                    Some(|w| w.dispatch(Action::ConfirmVoiceSwitch)),
                )),
        );
    col()
        .key("voice/switch-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(look.rail.alpha(0.75))
        .center()
        .child(modal)
}

fn mute_action(w: &mut Window) {
    w.dispatch(Action::Voice(voice::Command::Mute(true)));
}

fn unmute_action(w: &mut Window) {
    w.dispatch(Action::Voice(voice::Command::Mute(false)));
}

fn deafen_action(w: &mut Window) {
    w.dispatch(Action::Voice(voice::Command::Deafen(true)));
}

fn undeafen_action(w: &mut Window) {
    w.dispatch(Action::Voice(voice::Command::Deafen(false)));
}
