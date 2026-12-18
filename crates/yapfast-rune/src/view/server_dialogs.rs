//! Invite, Leave Server/Group, and Channel create/duplicate/delete modals.

use rune::{Align, El, col, el, row, text, text_input};
use yapfast_core::{
    application::{
        Action, ChannelAsk, ChannelDialog, INVITE_AGES, INVITE_USES, InviteDialog, LeaveDialog,
    },
    chat::{ChannelKind, ChannelSettings},
    i18n::tr,
};

use super::kit::{Kind, button, small_button};
use crate::{
    look::{rgb, type_},
    window::Window,
};

/// Modal dialog for generating and sharing a server/channel invite link.
pub fn invite_modal(w: &Window, dialog: &InviteDialog) -> El {
    let look = &w.look;
    let mut ages = row().w_full().gap(6.0).wrap();
    for &age in &INVITE_AGES {
        let uses = dialog.max_uses;
        let label = match age {
            0 => "Never".to_owned(),
            1800 => "30m".to_owned(),
            3600 => "1h".to_owned(),
            s if s < 86_400 => format!("{}h", s / 3600),
            s => format!("{}d", s / 86_400),
        };
        ages = ages.child(small_button(
            look,
            format!("invite/age/{age}"),
            label,
            if dialog.max_age == age {
                Kind::Primary
            } else {
                Kind::Plain
            },
            move |w| {
                w.dispatch(Action::MakeInvite {
                    max_age: age,
                    max_uses: uses,
                });
            },
        ));
    }

    let mut uses_row = row().w_full().gap(6.0).wrap();
    for &uses in &INVITE_USES {
        let age = dialog.max_age;
        let label = if uses == 0 {
            "No limit".to_owned()
        } else {
            format!("{uses}x")
        };
        uses_row = uses_row.child(small_button(
            look,
            format!("invite/uses/{uses}"),
            label,
            if dialog.max_uses == uses {
                Kind::Primary
            } else {
                Kind::Plain
            },
            move |w| {
                w.dispatch(Action::MakeInvite {
                    max_age: age,
                    max_uses: uses,
                });
            },
        ));
    }

    let link_text = dialog.link.clone().unwrap_or_else(|| {
        if dialog.making {
            "Generating link…".into()
        } else {
            String::new()
        }
    });

    let mut modal = col()
        .key("invite/modal")
        .w(440.0)
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(look.sidebar)
        .child(
            row()
                .w_full()
                .items_center()
                .child(
                    text(format!("Invite to {}", dialog.server))
                        .font(type_::TITLE)
                        .color(look.text)
                        .grow(1.0)
                        .truncate(),
                )
                .child(small_button(look, "invite/close", "×", Kind::Plain, |w| {
                    w.dispatch(Action::CloseInvite);
                })),
        )
        .child(
            text(format!("Channel: #{}", dialog.channel))
                .font(type_::SMALL)
                .color(look.secondary),
        )
        .child(
            row()
                .w_full()
                .padding(10.0)
                .radius(6.0)
                .fill(look.field)
                .child(
                    text(link_text)
                        .font(type_::ROW)
                        .color(look.text)
                        .selectable(true)
                        .grow(1.0)
                        .truncate(),
                ),
        )
        .child(text("EXPIRE AFTER").font(type_::HEADING).color(look.muted))
        .child(ages)
        .child(text("MAX USES").font(type_::HEADING).color(look.muted))
        .child(uses_row);
    if let Some(err) = &dialog.error {
        modal = modal.child(text(err.clone()).font(type_::SMALL).color(look.danger));
    }
    modal = modal.child(row().w_full().justify_end().child(button(
        look,
        "invite/done",
        tr("Close"),
        Kind::Primary,
        Some(|w| w.dispatch(Action::CloseInvite)),
    )));
    backdrop("invite/backdrop", modal, |w| {
        w.dispatch(Action::CloseInvite);
    })
}

/// Modal confirmation before leaving a server or group DM.
pub fn leave_modal(w: &Window, dialog: &LeaveDialog) -> El {
    let look = &w.look;
    let title = if dialog.group {
        format!("Leave {}", dialog.name)
    } else {
        format!("Leave '{}'?", dialog.name)
    };
    let mut modal = col()
        .key("leave/modal")
        .w(400.0)
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(look.sidebar)
        .child(text(title).font(type_::TITLE).color(look.text))
        .child(
            text("You will need a new invite to rejoin.")
                .font(type_::ROW)
                .color(look.secondary)
                .wrap(),
        );
    if dialog.group {
        let silent = dialog.silent;
        modal = modal.child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    text("Leave silently")
                        .font(type_::ROW)
                        .color(look.text)
                        .grow(1.0),
                )
                .child(small_button(
                    look,
                    "leave/silent",
                    if silent { "On" } else { "Off" },
                    if silent { Kind::Primary } else { Kind::Plain },
                    |w| w.dispatch(Action::ToggleSilentLeave),
                )),
        );
    }
    if let Some(err) = &dialog.error {
        modal = modal.child(text(err.clone()).font(type_::SMALL).color(look.danger));
    }
    modal = modal.child(
        row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .child(button(
                look,
                "leave/cancel",
                tr("Cancel"),
                Kind::Plain,
                Some(|w| w.dispatch(Action::CloseLeave)),
            ))
            .child(
                button(
                    look,
                    "leave/confirm",
                    "Leave",
                    Kind::Plain,
                    (!dialog.leaving).then_some(|w: &mut Window| w.dispatch(Action::Leave)),
                )
                .fill(look.danger),
            ),
    );
    backdrop("leave/backdrop", modal, |w| {
        w.dispatch(Action::CloseLeave);
    })
}

/// Modal dialog for creating, duplicating, or deleting a channel.
pub fn channel_modal(w: &Window, dialog: &ChannelDialog) -> El {
    let look = &w.look;
    let is_delete = matches!(dialog.ask, ChannelAsk::Delete(_));
    let title = match &dialog.ask {
        ChannelAsk::Create { .. } => tr("Create Channel").to_owned(),
        ChannelAsk::Duplicate(_) => format!("Duplicate #{}", dialog.name),
        ChannelAsk::Delete(_) => format!("Delete #{}?", dialog.name),
        ChannelAsk::EditThread(_) | ChannelAsk::EditThreadTags(_) => "Edit Thread".to_owned(),
        ChannelAsk::ArchiveThread { archived, .. } => {
            if *archived {
                "Archive Thread".to_owned()
            } else {
                "Unarchive Thread".to_owned()
            }
        }
    };
    let mut modal = col()
        .key("channel-dialog/modal")
        .w(420.0)
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(look.sidebar)
        .child(text(title).font(type_::TITLE).color(look.text));
    if is_delete {
        modal = modal.child(
            text("This action cannot be undone.")
                .font(type_::ROW)
                .color(look.secondary),
        );
    } else {
        if matches!(dialog.ask, ChannelAsk::Create { .. }) {
            let cur = w.servers_ui.channel_kind;
            let kind_btn = |key: &str, label: &str, kind: ChannelKind| {
                small_button(
                    look,
                    key,
                    label,
                    if cur == kind {
                        Kind::Primary
                    } else {
                        Kind::Plain
                    },
                    move |w| w.servers_ui.channel_kind = kind,
                )
            };
            modal = modal.child(
                row()
                    .gap(6.0)
                    .child(kind_btn(
                        "channel-dialog/kind-text",
                        "Text",
                        ChannelKind::Text,
                    ))
                    .child(kind_btn(
                        "channel-dialog/kind-voice",
                        "Voice",
                        ChannelKind::Voice,
                    ))
                    .child(kind_btn(
                        "channel-dialog/kind-cat",
                        "Category",
                        ChannelKind::Category,
                    )),
            );
        }
        modal = modal.child(
            text_input(&w.servers_ui.channel_name, type_::ROW)
                .key("channel-dialog/name")
                .label("Channel Name")
                .placeholder("new-channel", look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .w_full()
                .h(36.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.servers_ui.channel_name),
        );
    }
    if let Some(err) = &dialog.error {
        modal = modal.child(text(err.clone()).font(type_::SMALL).color(look.danger));
    }
    let save_label = if is_delete { "Delete" } else { tr("Create") };
    let mut submit = button(
        look,
        "channel-dialog/submit",
        save_label,
        if is_delete {
            Kind::Plain
        } else {
            Kind::Primary
        },
        (!dialog.saving).then_some(|w: &mut Window| {
            let kind = w.servers_ui.channel_kind;
            let mut settings = w
                .client
                .state()
                .channel_dialog
                .as_ref()
                .and_then(|d| d.settings.clone())
                .unwrap_or_else(|| ChannelSettings {
                    name: String::new(),
                    topic: String::new(),
                    slowmode: 0,
                    nsfw: false,
                    rtc_region: None,
                    voice_regions: std::sync::Arc::from([]),
                    voice_regions_unavailable: false,
                });
            settings.name.clone_from(&w.servers_ui.channel_name.text);
            settings.topic.clone_from(&w.servers_ui.channel_topic.text);
            w.dispatch(Action::SaveChannel { kind, settings });
        }),
    );
    if is_delete {
        submit = submit.fill(look.danger);
    }
    modal = modal.child(
        row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .child(button(
                look,
                "channel-dialog/cancel",
                tr("Cancel"),
                Kind::Plain,
                Some(|w| w.dispatch(Action::CloseChannelDialog)),
            ))
            .child(submit),
    );
    backdrop("channel-dialog/backdrop", modal, |w| {
        w.dispatch(Action::CloseChannelDialog);
    })
}

fn backdrop(key: &str, modal: El, dismiss: fn(&mut Window)) -> El {
    el().w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .child(
            el().key(key)
                .w_full()
                .h_full()
                .absolute(0.0, 0.0)
                .fill(rgb(0x000000).alpha(0.55))
                .on_press(dismiss),
        )
        .child(el().w_full().h_full().center().child(modal))
}
