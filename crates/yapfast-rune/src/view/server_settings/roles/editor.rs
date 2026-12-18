//! Role editor inside Server Settings > Roles: Display (name, colour, icon,
//! hoist, mentionable), Permissions (grouped switches with lock explanations),
//! and Members tab delegation.

use rune::{El, col, el, row, text};
use yapfast_core::{
    application::{
        Action, DEFAULT_ROLE_COLOR, PermissionLock, ROLE_COLORS, ROLE_PERMISSIONS, RoleDraft,
        RoleInput, RoleRules, RoleTab, RolesPage,
    },
    chat::ServerPicture,
    i18n::tr,
};

use super::super::form;
use super::members;
use crate::{
    look::{Look, rgb, type_},
    view::kit::{Kind, line, small_button},
    window::Window,
};

pub fn view(w: &Window, page: &RolesPage, draft: &RoleDraft, rules: &RoleRules) -> El {
    let look = &w.look;
    let everyone = page.is_everyone(&draft.id);
    let role = page.role(&draft.id);
    let editable = role.is_some_and(|r| rules.lock(&r.id, r.position).is_none());

    let header = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(small_button(
            look,
            "server-settings/role-editor/back",
            tr("← Back"),
            Kind::Plain,
            |w| w.dispatch(Action::Roles(RoleInput::Open(None))),
        ))
        .child(form::title(look, &draft.name));

    let mut tabs = row().w_full().gap(8.0);
    if !everyone {
        tabs = tabs.child(tab_btn(
            look,
            "display",
            tr("Display"),
            draft.tab == RoleTab::Display,
            RoleTab::Display,
        ));
    }
    tabs = tabs.child(tab_btn(
        look,
        "permissions",
        tr("Permissions"),
        draft.tab == RoleTab::Permissions,
        RoleTab::Permissions,
    ));
    if !everyone {
        tabs = tabs.child(tab_btn(
            look,
            "members",
            tr("Members"),
            draft.tab == RoleTab::Members,
            RoleTab::Members,
        ));
    }

    let content = match draft.tab {
        RoleTab::Display => display_tab(w, page, draft, rules, editable),
        RoleTab::Permissions => permissions_tab(w, draft, rules, editable),
        RoleTab::Members => members::tab(w, page, draft, editable),
    };

    col()
        .key("server-settings/role-editor")
        .w_full()
        .gap(16.0)
        .child(header)
        .child(tabs)
        .child(line(look))
        .child(content)
}

fn tab_btn(look: &Look, key: &str, label: &str, active: bool, tab: RoleTab) -> El {
    row()
        .key(format!("server-settings/role-editor/tab/{key}"))
        .role("button")
        .label(label)
        .focusable(true)
        .h(32.0)
        .px(12.0)
        .center()
        .radius(6.0)
        .fill(if active { look.active } else { look.rail })
        .hover(look.hover)
        .on_press(move |w: &mut Window| w.dispatch(Action::Roles(RoleInput::Tab(tab))))
        .child(
            text(label.to_owned())
                .font(if active { type_::NAME } else { type_::ROW })
                .color(if active { look.text } else { look.secondary }),
        )
}

fn display_tab(
    w: &Window,
    page: &RolesPage,
    draft: &RoleDraft,
    rules: &RoleRules,
    editable: bool,
) -> El {
    let look = &w.look;
    let mut body = col().w_full().gap(16.0);

    body = body.child(form::group([
        form::heading(look, tr("Role Name")),
        if editable {
            form::field(
                look,
                &w.server_settings_ui.role_name.edit,
                "server-settings/role-editor/name",
                tr("Role Name"),
                tr("New Role"),
                |w| &mut w.server_settings_ui.role_name.edit,
            )
        } else {
            text(draft.name.clone()).font(type_::ROW).color(look.muted)
        },
    ]));

    let mut row1 = row().w_full().gap(6.0).child(swatch(
        look,
        "default",
        DEFAULT_ROLE_COLOR,
        draft.color == 0 || draft.color == DEFAULT_ROLE_COLOR,
        editable,
    ));
    let mut row2 = row().w_full().gap(6.0);
    for (idx, &color) in ROLE_COLORS.iter().enumerate() {
        let chip = swatch(
            look,
            &format!("{idx}"),
            color,
            draft.color == color,
            editable,
        );
        if idx < 10 {
            row1 = row1.child(chip);
        } else {
            row2 = row2.child(chip);
        }
    }
    body = body.child(form::group([
        form::heading(look, tr("Role Color")),
        col().w_full().gap(6.0).child(row1).child(row2),
    ]));

    if page.icon_editable(rules) {
        let icon_preview = page
            .open_role()
            .and_then(|r| r.icon.as_deref())
            .and_then(|url| w.icon(Some(url), 36.0, 6.0))
            .unwrap_or_else(|| {
                row()
                    .size(36.0, 36.0)
                    .radius(6.0)
                    .fill(look.field)
                    .center()
                    .child(
                        text(draft.emoji.clone().unwrap_or_else(|| "★".into()))
                            .font(type_::ROW)
                            .color(look.text),
                    )
            });
        body = body.child(form::group([
            form::heading(look, tr("Role Icon")),
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(icon_preview)
                .child(small_button(
                    look,
                    "server-settings/role-editor/upload-icon",
                    tr("Choose Image"),
                    Kind::Plain,
                    |w| w.pick_server_picture(ServerPicture::RoleIcon),
                ))
                .child(small_button(
                    look,
                    "server-settings/role-editor/remove-icon",
                    tr("Remove"),
                    Kind::Plain,
                    |w| w.dispatch(Action::RemoveServerPicture(ServerPicture::RoleIcon)),
                )),
            form::field(
                look,
                &w.server_settings_ui.role_emoji.edit,
                "server-settings/role-editor/emoji",
                tr("Emoji"),
                tr("Or type a Unicode emoji"),
                |w| &mut w.server_settings_ui.role_emoji.edit,
            ),
        ]));
    }

    body = body
        .child(form::switch(
            look,
            "server-settings/role-editor/hoist",
            tr("Display role members separately from online members"),
            None,
            draft.hoist,
            editable.then(|| form::act(RoleInput::Hoist, Action::Roles)),
        ))
        .child(form::switch(
            look,
            "server-settings/role-editor/mentionable",
            tr("Allow anyone to @mention this role"),
            Some(tr(
                "Members with Manage Messages permission can always mention this role.",
            )),
            draft.mentionable,
            editable.then(|| form::act(RoleInput::Mentionable, Action::Roles)),
        ));
    body
}

fn swatch(look: &Look, key: &str, color: u32, selected: bool, editable: bool) -> El {
    let mut cell = el()
        .key(format!("server-settings/role-editor/color/{key}"))
        .size(28.0, 28.0)
        .radius(6.0)
        .fill(rgb(color));
    if selected {
        cell = cell.child(
            row()
                .size(28.0, 28.0)
                .center()
                .child(text("✓").font(type_::NAME).color(rgb(0xffffff))),
        );
    }
    if editable {
        cell = cell
            .role("button")
            .label(format!("#{color:06x}"))
            .focusable(true)
            .on_press(move |w: &mut Window| w.dispatch(Action::Roles(RoleInput::Color(color))));
    } else {
        let _ = look;
    }
    cell
}

fn permissions_tab(w: &Window, draft: &RoleDraft, rules: &RoleRules, editable: bool) -> El {
    let look = &w.look;
    let query = w
        .server_settings_ui
        .role_perm_search
        .edit
        .text
        .to_lowercase();
    let mut body = col().w_full().gap(14.0).child(
        row()
            .w_full()
            .gap(10.0)
            .items_center()
            .child(el().grow(1.0).min_w(0.0).child(form::field(
                look,
                &w.server_settings_ui.role_perm_search.edit,
                "server-settings/role-editor/perm-search",
                tr("Search permissions"),
                tr("Search permissions"),
                |w| &mut w.server_settings_ui.role_perm_search.edit,
            )))
            .child(if editable {
                small_button(
                    look,
                    "server-settings/role-editor/clear-perms",
                    tr("Clear Permissions"),
                    Kind::Plain,
                    |w| w.dispatch(Action::Roles(RoleInput::ClearPermissions)),
                )
            } else {
                el()
            }),
    );

    for group in &ROLE_PERMISSIONS {
        let matches: Vec<_> = group
            .permissions
            .iter()
            .filter(|perm| {
                query.is_empty()
                    || tr(perm.title).to_lowercase().contains(&query)
                    || tr(perm.description).to_lowercase().contains(&query)
            })
            .collect();
        if matches.is_empty() {
            continue;
        }
        let mut section = col()
            .w_full()
            .gap(6.0)
            .child(form::heading(look, tr(group.heading)));
        for perm in matches {
            let bit = 1u64 << perm.bit;
            let on = draft.permissions & bit != 0;
            let lock = if editable {
                rules.permission_lock(&draft.id, bit, on)
            } else {
                Some(PermissionLock::NotHeld)
            };
            let mut desc = tr(perm.description).to_owned();
            if let Some(warning) = perm.warning {
                desc.push(' ');
                desc.push_str(tr(warning));
            }
            if editable && let Some(reason) = lock {
                desc.push_str(" — ");
                desc.push_str(match reason {
                    PermissionLock::NotHeld => tr("You do not hold this permission."),
                    PermissionLock::WouldLose => {
                        tr("Removing this would lock you out of this permission.")
                    }
                });
            }
            section = section.child(form::switch(
                look,
                format!("server-settings/role-editor/perm/{}", perm.bit),
                tr(perm.title),
                Some(&desc),
                on,
                (editable && lock.is_none())
                    .then(|| form::act(RoleInput::Permission(bit), Action::Roles)),
            ));
        }
        body = body.child(section);
    }
    body
}
