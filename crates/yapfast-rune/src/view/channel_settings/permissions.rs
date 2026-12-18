//! Permissions page inside Channel Settings: private channel toggle, sync
//! with parent category, role/member overwrite selector, 3-state (Deny /
//! Neutral / Allow) permission toggles, add-overwrite picker, and confirmation
//! dialogs.

use rune::{El, col, el, row, text};
use yapfast_core::{
    application::{
        Action, ChannelInput, ChannelSettingsScreen, OverwriteConfirm, OverwriteState, Overwrites,
        channel_groups, channel_permission,
    },
    chat::ChannelKind,
    i18n::{fill, tr},
};

use super::super::{
    kit::{Kind, button, line, small_button},
    server_settings::{form, over},
};
use crate::{
    look::{Look, rgb, type_},
    window::Window,
};

pub fn view(w: &Window, core: &ChannelSettingsScreen) -> El {
    let look = &w.look;
    let app = &w.client.app;
    let rules = app.overwrite_rules(&core.room);
    let access = if core.kind == ChannelKind::Voice {
        (1u64 << 10) | (1u64 << 20)
    } else {
        1u64 << 10
    };
    let private = core.permissions.private(access);
    let listed = app.listed_overwrites();
    let shown = core.permissions.shown();
    let everyone = core.permissions.is_everyone(&shown);

    let mut body = col()
        .w_full()
        .gap(16.0)
        .child(form::title(look, tr("Permissions")));

    if let Some((_cat_id, cat_name)) = app.sync_category(&core.room)
        && !app.synced(&core.room)
    {
        body = body.child(
            row()
                .w_full()
                .padding(10.0)
                .gap(10.0)
                .items_center()
                .radius(6.0)
                .fill(look.rail)
                .child(
                    text(fill(
                        tr("Permissions are not synced with {0}."),
                        &[&cat_name],
                    ))
                    .font(type_::SMALL)
                    .color(look.secondary)
                    .grow(1.0)
                    .truncate(),
                )
                .child(small_button(
                    look,
                    "channel-settings/perms/sync",
                    tr("Sync Now"),
                    Kind::Plain,
                    |w| w.dispatch(Action::ChannelSettings(ChannelInput::Sync)),
                )),
        );
    }

    body = body.child(form::switch(
        look,
        "channel-settings/perms/private",
        tr("Private Channel"),
        Some(tr(
            "Only selected members and roles will be able to view this channel.",
        )),
        private,
        (!core.saving && !rules.locked(10))
            .then(|| form::act(ChannelInput::Private(!private), Action::ChannelSettings)),
    ));

    body = body.child(line(look));

    let mut target_col = col().w(200.0).gap(4.0).child(
        row()
            .w_full()
            .items_center()
            .child(form::heading(look, tr("ROLES/MEMBERS")))
            .child(el().grow(1.0))
            .child(small_button(
                look,
                "channel-settings/perms/add",
                "+",
                Kind::Plain,
                |w| w.dispatch(Action::ChannelSettings(ChannelInput::Adding(true))),
            )),
    );

    for ov in &listed {
        let label = app.overwrite_name(&core.room, ov);
        let active = ov.id == core.permissions.selected;
        let id = ov.id.clone();
        target_col = target_col.child(
            row()
                .key(format!("channel-settings/perms/target/{}", ov.id))
                .role("button")
                .label(label.as_str())
                .focusable(true)
                .w_full()
                .h(30.0)
                .px(8.0)
                .items_center()
                .radius(4.0)
                .fill(if active { look.active } else { look.rail })
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::ChannelSettings(ChannelInput::Select(id.clone())));
                })
                .child(
                    text(label)
                        .font(if active { type_::NAME } else { type_::ROW })
                        .color(if active { look.text } else { look.secondary })
                        .truncate(),
                ),
        );
    }

    let mut perms_col = col().grow(1.0).min_w(0.0).gap(12.0);
    if !everyone && core.permissions.has(&shown.id) {
        perms_col = perms_col.child(
            row()
                .w_full()
                .items_center()
                .child(form::heading(look, &app.overwrite_name(&core.room, &shown)))
                .child(el().grow(1.0))
                .child(small_button(
                    look,
                    "channel-settings/perms/remove",
                    tr("Remove"),
                    Kind::Danger,
                    |w| w.dispatch(Action::ChannelSettings(ChannelInput::Remove)),
                )),
        );
    }

    for (heading, bits) in channel_groups(core.kind) {
        let mut section = col()
            .w_full()
            .gap(6.0)
            .child(form::heading(look, tr(heading)));
        for &bit in *bits {
            let (title, desc) = channel_permission(bit, core.kind, everyone);
            let current = Overwrites::state(&shown, bit);
            let locked = rules.locked(bit) || core.saving;
            section = section.child(overwrite_row(
                look,
                bit,
                tr(title),
                tr(desc),
                current,
                locked,
            ));
        }
        perms_col = perms_col.child(section);
    }

    body.child(
        row()
            .w_full()
            .gap(16.0)
            .items_start()
            .child(target_col)
            .child(perms_col),
    )
}

fn overwrite_row(
    look: &Look,
    bit: u32,
    title: &str,
    desc: &str,
    current: OverwriteState,
    locked: bool,
) -> El {
    let btn = |side: &str, symbol: &str, target: OverwriteState, tint: u32| {
        let active = current == target;
        let mut chip = row()
            .key(format!("channel-settings/perms/bit/{bit}/{side}"))
            .role("button")
            .label(format!("{title} {side}"))
            .focusable(!locked)
            .size(28.0, 26.0)
            .center()
            .radius(4.0)
            .fill(if active { rgb(tint) } else { look.field })
            .child(text(symbol).font(type_::SMALL).color(if active {
                rgb(0xffffff)
            } else {
                look.muted
            }));
        if !locked {
            chip = chip.on_press(move |w: &mut Window| {
                w.dispatch(Action::ChannelSettings(ChannelInput::Set(bit, target)));
            });
        }
        chip
    };
    row()
        .w_full()
        .py(6.0)
        .gap(12.0)
        .items_center()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(title.to_owned()).font(type_::ROW).color(if locked {
                    look.muted
                } else {
                    look.text
                }))
                .child(form::note(look, desc)),
        )
        .child(
            row()
                .gap(2.0)
                .child(btn("deny", "✕", OverwriteState::Deny, 0xda373c))
                .child(btn("neutral", "/", OverwriteState::Neutral, 0x4e5058))
                .child(btn("allow", "✓", OverwriteState::Allow, 0x23a55a)),
        )
}

pub fn confirm_dialog(w: &Window, core: &ChannelSettingsScreen) -> El {
    let look = &w.look;
    let Some(confirm) = &core.permissions.confirm else {
        return el();
    };
    let (heading, msg, ok_label, danger, only_ok) = match confirm {
        OverwriteConfirm::Remove(id) => {
            let ov = core
                .permissions
                .draft()
                .into_iter()
                .find(|o| &o.id == id)
                .unwrap_or_default();
            let name = w.client.app.overwrite_name(&core.room, &ov);
            (
                tr("Remove Permission Overwrite"),
                fill(tr("Remove custom permissions for {0}?"), &[&name]),
                tr("Remove"),
                true,
                false,
            )
        }
        OverwriteConfirm::Sync => (
            tr("Sync Permissions"),
            tr("This will replace this channel's permissions with its category's permissions.")
                .to_owned(),
            tr("Sync"),
            true,
            false,
        ),
        OverwriteConfirm::DenySelf(name) => (
            tr("Permission Denied"),
            fill(
                tr("Changing this for {0} would lock you out of this channel."),
                &[name],
            ),
            tr("OK"),
            false,
            true,
        ),
    };
    let mut actions = row().w_full().gap(8.0).child(el().grow(1.0));
    if !only_ok {
        actions = actions.child(button(
            look,
            "channel-settings/confirm/cancel",
            tr("Cancel"),
            Kind::Plain,
            Some(|w| w.dispatch(Action::ChannelSettings(ChannelInput::Cancel))),
        ));
    }
    actions = actions.child(button(
        look,
        "channel-settings/confirm/ok",
        ok_label,
        if danger { Kind::Danger } else { Kind::Primary },
        Some(if only_ok {
            |w: &mut Window| w.dispatch(Action::ChannelSettings(ChannelInput::Cancel))
        } else {
            |w: &mut Window| w.dispatch(Action::ChannelSettings(ChannelInput::Confirm))
        }),
    ));
    over(
        look,
        col()
            .key("channel-settings/confirm-dialog")
            .w(420.0)
            .padding(20.0)
            .gap(14.0)
            .radius(10.0)
            .fill(look.raised)
            .child(form::heading(look, heading))
            .child(form::note(look, &msg))
            .child(actions),
    )
}

pub fn add_dialog(w: &Window, core: &ChannelSettingsScreen) -> El {
    let look = &w.look;
    let app = &w.client.app;
    let Some(adding) = &core.permissions.adding else {
        return el();
    };
    let listed = app.listed_overwrites();
    let free = |id: &str| !listed.iter().any(|known| known.id == id);
    let q = adding.query.trim().to_lowercase();

    let mut list = col().w_full().gap(4.0);
    for role in app
        .server_roles(&core.room)
        .into_iter()
        .filter(|r| free(&r.id))
        .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q))
    {
        let id = role.id.clone();
        list = list.child(
            row()
                .key(format!("channel-settings/add/role/{}", role.id))
                .role("button")
                .label(role.name.as_str())
                .focusable(true)
                .w_full()
                .h(32.0)
                .px(8.0)
                .items_center()
                .gap(8.0)
                .radius(4.0)
                .fill(look.chat)
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::ChannelSettings(ChannelInput::Add(id.clone(), None)));
                })
                .child(
                    el().size(10.0, 10.0)
                        .radius(5.0)
                        .fill(rgb(role.color.unwrap_or(0x99aab5))),
                )
                .child(text(role.name).font(type_::ROW).color(look.text).truncate()),
        );
    }
    for member in adding.found.iter().filter(|m| free(&m.id)) {
        let id = member.id.clone();
        let copy = member.clone();
        list = list.child(
            row()
                .key(format!("channel-settings/add/member/{}", member.id))
                .role("button")
                .label(member.name.as_str())
                .focusable(true)
                .w_full()
                .h(32.0)
                .px(8.0)
                .items_center()
                .radius(4.0)
                .fill(look.chat)
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::ChannelSettings(ChannelInput::Add(
                        id.clone(),
                        Some(copy.clone()),
                    )));
                })
                .child(
                    text(member.name.clone())
                        .font(type_::ROW)
                        .color(look.text)
                        .truncate(),
                ),
        );
    }

    over(
        look,
        col()
            .key("channel-settings/add-dialog")
            .w(440.0)
            .padding(20.0)
            .gap(12.0)
            .radius(10.0)
            .fill(look.raised)
            .child(form::heading(look, tr("Add roles or members")))
            .child(form::field(
                look,
                &w.channel_settings_ui.add_query,
                "channel-settings/add/query",
                tr("Search roles or members"),
                tr("Search roles or members"),
                |w| &mut w.channel_settings_ui.add_query,
            ))
            .child(list)
            .child(row().w_full().child(el().grow(1.0)).child(button(
                look,
                "channel-settings/add/cancel",
                tr("Cancel"),
                Kind::Plain,
                Some(|w| w.dispatch(Action::ChannelSettings(ChannelInput::Adding(false)))),
            ))),
    )
}
