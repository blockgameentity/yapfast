//! Server Settings > Roles: role list with search, create, reorder, duplicate,
//! and delete, plus the open role editor (Display / Permissions / Members) and
//! confirmation/add-members dialogs.

mod editor;
mod members;

use rune::{El, col, el, row, text};
use yapfast_core::{
    application::{Action, RoleConfirm, RoleInput, RoleLock, RoleRules, RolesPage, ServerSettings},
    chat::{RoleDetail, RoleManager},
    i18n::{fill, tr},
};

use super::{form, over};
use crate::{
    look::{Look, rgb, type_},
    view::kit::{Kind, button, line, small_button},
    window::Window,
};

pub fn roles(w: &Window, core: &ServerSettings, page: &RolesPage) -> El {
    let rules = w.client.app.role_rules(&core.server);
    if let Some(draft) = &page.open {
        return editor::view(w, page, draft, &rules);
    }
    list(w, page, &rules)
}

fn list(w: &Window, page: &RolesPage, rules: &RoleRules) -> El {
    let look = &w.look;
    let header = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(form::title(look, tr("Roles")))
        .child(el().grow(1.0))
        .child(small_button(
            look,
            "server-settings/roles/create",
            tr("Create Role"),
            Kind::Primary,
            |w| w.dispatch(Action::Roles(RoleInput::Create)),
        ));

    let mut body = col()
        .w_full()
        .gap(16.0)
        .child(header)
        .child(form::note(
            look,
            tr("Use roles to group your server members and assign permissions."),
        ))
        .child(form::field(
            look,
            &w.server_settings_ui.role_search.edit,
            "server-settings/roles/search",
            tr("Search roles"),
            tr("Search roles"),
            |w| &mut w.server_settings_ui.role_search.edit,
        ));

    let listed = page.listed();
    let count = page.order.len();
    for (idx, role) in listed.iter().enumerate() {
        let locked = rules.lock(&role.id, role.position);
        let can_edit = locked.is_none();
        let can_assign = can_edit && role.managed.is_none();
        let order_pos = page
            .order
            .iter()
            .position(|id| id == &role.id)
            .unwrap_or(idx);
        let can_up = can_edit
            && order_pos > 0
            && page
                .order
                .get(order_pos - 1)
                .and_then(|id| page.role(id))
                .is_some_and(|prev| rules.lock(&prev.id, prev.position).is_none());
        let can_down = can_edit && order_pos + 1 < count;
        body = body.child(role_row(
            w,
            look,
            role,
            locked,
            can_up.then_some(order_pos - 1),
            can_down.then_some(order_pos + 1),
            can_assign,
            false,
        ));
    }

    if let Some(everyone) = page.everyone() {
        let locked = rules.lock(&everyone.id, everyone.position);
        body = body
            .child(line(look))
            .child(role_row(w, look, everyone, locked, None, None, false, true));
    }
    body
}

#[allow(
    clippy::too_many_arguments,
    reason = "matches the per-row state computed in the role list"
)]
fn role_row(
    w: &Window,
    look: &Look,
    role: &RoleDetail,
    locked: Option<RoleLock>,
    move_up: Option<usize>,
    move_down: Option<usize>,
    can_manage: bool,
    is_everyone: bool,
) -> El {
    let dot_color = if role.color == 0 {
        look.muted
    } else {
        rgb(role.color)
    };
    let badge = if let Some(url) = role.icon.as_deref()
        && let Some(pic) = w.icon(Some(url), 20.0, 4.0)
    {
        pic
    } else if let Some(emoji) = &role.unicode_emoji {
        text(emoji.clone()).font(type_::ROW).color(look.text)
    } else {
        el().size(12.0, 12.0).radius(6.0).fill(dot_color)
    };

    let mut subtitle = fill(tr("{0} members"), &[&role.members]);
    if let Some(managed) = role.managed {
        let label = match managed {
            RoleManager::Bot => tr("Bot"),
            RoleManager::Booster => tr("Server Booster"),
            RoleManager::Integration => tr("Integration"),
        };
        subtitle.push_str(" · ");
        subtitle.push_str(label);
    }
    if let Some(lock) = locked {
        subtitle.push_str(" · ");
        subtitle.push_str(match lock {
            RoleLock::Highest => tr("Highest role"),
            RoleLock::Higher => tr("Above your highest role"),
        });
    }

    let mut r = row()
        .key(format!("server-settings/role/{}", role.id))
        .w_full()
        .padding(10.0)
        .gap(10.0)
        .items_center()
        .radius(6.0)
        .fill(look.rail)
        .child(row().size(22.0, 22.0).center().child(badge))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(role.name.clone())
                        .font(type_::NAME)
                        .color(look.text)
                        .truncate(),
                )
                .child(
                    text(subtitle)
                        .font(type_::SMALL)
                        .color(look.muted)
                        .truncate(),
                ),
        );

    if !is_everyone && let Some(to) = move_up {
        let id = role.id.clone();
        r = r.child(small_button(
            look,
            format!("server-settings/role/{}/up", role.id),
            "↑",
            Kind::Plain,
            move |w| {
                w.dispatch(Action::Roles(RoleInput::Move {
                    role: id.clone(),
                    to,
                }));
            },
        ));
    }
    if !is_everyone && let Some(to) = move_down {
        let id = role.id.clone();
        r = r.child(small_button(
            look,
            format!("server-settings/role/{}/down", role.id),
            "↓",
            Kind::Plain,
            move |w| {
                w.dispatch(Action::Roles(RoleInput::Move {
                    role: id.clone(),
                    to,
                }));
            },
        ));
    }

    let edit_id = role.id.clone();
    r = r.child(small_button(
        look,
        format!("server-settings/role/{}/edit", role.id),
        if locked.is_none() {
            tr("Edit")
        } else {
            tr("View")
        },
        Kind::Plain,
        move |w| w.dispatch(Action::Roles(RoleInput::Open(Some(edit_id.clone())))),
    ));

    if can_manage {
        let dup_id = role.id.clone();
        let del_id = role.id.clone();
        r = r
            .child(small_button(
                look,
                format!("server-settings/role/{}/duplicate", role.id),
                tr("Copy"),
                Kind::Plain,
                move |w| w.dispatch(Action::Roles(RoleInput::Duplicate(dup_id.clone()))),
            ))
            .child(small_button(
                look,
                format!("server-settings/role/{}/delete", role.id),
                tr("Delete"),
                Kind::Danger,
                move |w| w.dispatch(Action::Roles(RoleInput::Delete(del_id.clone()))),
            ));
    }
    r
}

pub fn confirm_dialog(w: &Window, page: &RolesPage) -> El {
    let look = &w.look;
    let Some(confirm) = &page.confirm else {
        return el();
    };
    let (heading, message, ok_label) = match confirm {
        RoleConfirm::Delete(id) => {
            let name = page.role(id).map(|r| r.name.as_str()).unwrap_or_default();
            (
                tr("Delete Role"),
                fill(
                    tr("Are you sure you want to delete role \"{0}\"?"),
                    &[&name],
                ),
                tr("Delete Role"),
            )
        }
        RoleConfirm::RemoveMember(member) => (
            tr("Remove Member"),
            fill(tr("Remove this role from {0}?"), &[&member.name]),
            tr("Remove"),
        ),
    };
    let card = col()
        .key("server-settings/role-confirm-dialog")
        .w(420.0)
        .padding(20.0)
        .gap(14.0)
        .radius(10.0)
        .fill(look.raised)
        .child(form::heading(look, heading))
        .child(form::note(look, &message))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(el().grow(1.0))
                .child(button(
                    look,
                    "server-settings/role-confirm/cancel",
                    tr("Cancel"),
                    Kind::Plain,
                    Some(|w| w.dispatch(Action::Roles(RoleInput::Cancel))),
                ))
                .child(button(
                    look,
                    "server-settings/role-confirm/ok",
                    ok_label,
                    Kind::Danger,
                    Some(|w| w.dispatch(Action::Roles(RoleInput::Confirm))),
                )),
        );
    over(look, card)
}

pub fn add_members_dialog(w: &Window, page: &RolesPage) -> El {
    members::add_members_dialog(w, page)
}
