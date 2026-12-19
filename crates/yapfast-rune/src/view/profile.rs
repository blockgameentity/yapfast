//! Compact profile beside the conversation or friends screen. The core fills
//! the initial member details with the service's profile when it arrives.

use rune::{El, ScrollSpec, TextEdit, col, el, row, text, text_input};
use yapfast_core::{
    application::{Action, MenuChoice, Navigation, ProfileView},
    chat::{Profile, RelationshipChange},
    i18n::{self, tr},
};

use super::{
    kit::{Kind, avatar, button, initials, small_button},
    markdown,
};
use crate::{
    look::{rgb, type_},
    window::Window,
};

pub fn view(w: &Window, view: &ProfileView) -> El {
    let look = &w.look;
    let state = w.client.state();
    let profile = &view.profile;
    let banner = w
        .banner(profile.banner.as_deref(), 84.0)
        .unwrap_or_else(|| {
            el().w_full()
                .h(48.0)
                .fill(profile.accent.map_or(look.accent, rgb))
        });
    let face = avatar(
        w,
        profile.avatar.as_deref(),
        &profile.name,
        68.0,
        profile.presence,
        look.sidebar,
    );
    let mut details = col().w_full().padding(16.0).gap(8.0).child(face).child(
        text(&profile.name)
            .font(type_::TITLE)
            .color(look.text)
            .wrap(),
    );
    for line in [&profile.handle, &profile.pronouns] {
        if !line.is_empty() {
            details = details.child(text(line).font(type_::SMALL).color(look.secondary).wrap());
        }
    }
    if !profile.badges.is_empty() {
        let mut badges = row().w_full().gap(4.0).wrap();
        for badge in &profile.badges {
            if let Some(icon) = w.icon(Some(&badge.icon), 20.0, 4.0) {
                badges = badges.child(icon.label(&badge.description));
            }
        }
        details = details.child(badges);
    }
    if let Some(extra_badges) = crate::plugins::plugin_profile_badges(w, &profile.id) {
        details = details.child(
            row()
                .key("plugin-slot/profile-badges")
                .w_full()
                .child(extra_badges),
        );
    }
    if let Some(actions) = actions(w, profile) {
        details = details.child(actions);
    }
    if view.loading {
        details = details.child(text(tr("Loading...")).font(type_::SMALL).color(look.muted));
    }
    if let Some(note) = &view.note {
        details = details.child(text(note).font(type_::SMALL).color(look.muted).wrap());
    }
    if profile.private {
        details = details.child(
            text(tr("Private Profile"))
                .font(type_::ROW)
                .color(look.muted),
        );
    } else {
        details = body(w, profile, details);
    }
    details = relations(w, profile, details);
    if let Some(extra_section) = crate::plugins::plugin_profile_section(w, &profile.id) {
        details = details.child(
            col()
                .key("plugin-slot/profile-section")
                .w_full()
                .child(extra_section),
        );
    }
    if !state.preview
        && !profile.id.is_empty()
        && !profile.id.starts_with('@')
        && state.discord_user.as_deref() != Some(profile.id.as_str())
    {
        details = note_editor(w, &profile.id, details);
    }
    col()
        .key("profile")
        .w(w.side(268.0))
        .h_full()
        .min_h(0.0)
        .fill(look.sidebar)
        .child(
            row()
                .w_full()
                .h(48.0)
                .px(12.0)
                .items_center()
                .children(w.back_lead())
                .child(
                    text(tr("Profile"))
                        .font(type_::TITLE)
                        .color(look.text)
                        .grow(1.0),
                )
                .child(button(
                    look,
                    "profile/close",
                    tr("Close"),
                    Kind::Plain,
                    Some(|w| {
                        w.save_profile_note();
                        w.profile_confirm = None;
                        w.dispatch(Action::CloseProfile);
                    }),
                )),
        )
        .child(banner)
        .child(
            col()
                .key(format!("profile/{}", profile.id))
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(details),
        )
}

fn actions(w: &Window, profile: &Profile) -> Option<El> {
    let look = &w.look;
    if let Some((target, change)) = &w.profile_confirm
        && target == &profile.id
    {
        let (prompt, label) = match change {
            RelationshipChange::Unfriend => (
                i18n::fill(tr("Remove {} as a friend?"), &[&profile.name]),
                tr("Remove friend"),
            ),
            RelationshipChange::Block => {
                (i18n::fill(tr("Block {}?"), &[&profile.name]), tr("Block"))
            }
            _ => return None,
        };
        let user = profile.id.clone();
        let change = *change;
        return Some(
            col()
                .w_full()
                .gap(6.0)
                .padding(8.0)
                .radius(6.0)
                .fill(look.raised)
                .child(text(prompt).font(type_::SMALL).color(look.text).wrap())
                .child(
                    row()
                        .gap(6.0)
                        .child(small_button(
                            look,
                            "profile/confirm-cancel",
                            tr("Cancel"),
                            Kind::Plain,
                            |w| w.profile_confirm = None,
                        ))
                        .child(
                            small_button(
                                look,
                                "profile/confirm-yes",
                                label,
                                Kind::Plain,
                                move |w| {
                                    w.profile_confirm = None;
                                    w.dispatch(Action::ChangeRelationship {
                                        user: user.clone(),
                                        change,
                                        location: "Profile",
                                    });
                                },
                            )
                            .fill(look.danger),
                        ),
                ),
        );
    }
    let choices = w.client.app.person_choices(&profile.id);
    let mut bar = row().w_full().gap(6.0).wrap();
    let mut any = false;
    let id = &profile.id;
    if choices.contains(&MenuChoice::Message) {
        let user = id.clone();
        bar = bar.child(small_button(
            look,
            "profile/message",
            tr("Message"),
            Kind::Primary,
            move |w| {
                w.save_profile_note();
                w.profile_confirm = None;
                w.dispatch(Action::CloseProfile);
                w.dispatch(Action::MessagePerson(user.clone()));
            },
        ));
        any = true;
    }
    if choices.contains(&MenuChoice::AddFriend) {
        let user = id.clone();
        bar = bar.child(small_button(
            look,
            "profile/add-friend",
            tr("Add Friend"),
            Kind::Plain,
            move |w| w.dispatch(Action::Befriend(user.clone())),
        ));
        any = true;
    } else if choices.contains(&MenuChoice::AcceptFriend) {
        let accept = id.clone();
        let ignore = id.clone();
        bar = bar
            .child(small_button(
                look,
                "profile/accept-friend",
                tr("Accept"),
                Kind::Primary,
                move |w| w.dispatch(Action::Befriend(accept.clone())),
            ))
            .child(small_button(
                look,
                "profile/ignore-friend",
                tr("Ignore"),
                Kind::Plain,
                move |w| w.dispatch(Action::RemoveFriendRequest(ignore.clone())),
            ));
        any = true;
    } else if choices.contains(&MenuChoice::CancelFriendRequest) {
        let user = id.clone();
        bar = bar.child(small_button(
            look,
            "profile/cancel-friend",
            tr("Cancel"),
            Kind::Plain,
            move |w| w.dispatch(Action::RemoveFriendRequest(user.clone())),
        ));
        any = true;
    }
    if choices.contains(&MenuChoice::Unfriend) {
        let user = id.clone();
        bar = bar.child(small_button(
            look,
            "profile/unfriend",
            tr("Remove friend"),
            Kind::Plain,
            move |w| w.profile_confirm = Some((user.clone(), RelationshipChange::Unfriend)),
        ));
        any = true;
    }
    if choices.contains(&MenuChoice::Block) {
        let user = id.clone();
        bar = bar.child(small_button(
            look,
            "profile/block",
            tr("Block"),
            Kind::Plain,
            move |w| w.profile_confirm = Some((user.clone(), RelationshipChange::Block)),
        ));
        any = true;
    } else if choices.contains(&MenuChoice::Unblock) {
        let user = id.clone();
        bar = bar.child(small_button(
            look,
            "profile/unblock",
            tr("Unblock"),
            Kind::Plain,
            move |w| {
                w.dispatch(Action::ChangeRelationship {
                    user: user.clone(),
                    change: RelationshipChange::Unblock,
                    location: "Profile",
                });
            },
        ));
        any = true;
    }
    any.then_some(bar)
}

fn body(w: &Window, profile: &Profile, mut details: El) -> El {
    let look = &w.look;
    if let Some(activity) = &profile.activity {
        details = details.child(
            text(activity)
                .font(type_::SMALL)
                .color(look.secondary)
                .wrap(),
        );
    }
    if !profile.bio.is_empty() {
        details = details.child(markdown::field(
            w,
            format!("bio/{}", profile.id),
            &profile.bio,
        ));
    }
    if profile.created.is_some() || profile.joined.is_some() {
        details = details.child(
            text(tr("Member Since"))
                .font(type_::HEADING)
                .color(look.muted),
        );
        if let Some(created) = &profile.created {
            details = details.child(text(created).font(type_::ROW).color(look.text));
        }
        if let Some(joined) = &profile.joined {
            let line = if profile.server_name.is_empty() {
                joined.clone()
            } else {
                format!("{} — {joined}", profile.server_name)
            };
            details = details.child(text(line).font(type_::SMALL).color(look.secondary).wrap());
        }
    }
    if !profile.roles.is_empty() {
        details = details.child(text(tr("Roles")).font(type_::HEADING).color(look.muted));
        for role in &profile.roles {
            details = details.child(
                row()
                    .gap(6.0)
                    .items_center()
                    .child(
                        el().size(9.0, 9.0)
                            .radius(4.5)
                            .fill(role.color.map_or(look.muted, rgb)),
                    )
                    .child(text(&role.name).font(type_::SMALL).color(look.text).wrap()),
            );
        }
    }
    details
}

fn relations(w: &Window, profile: &Profile, mut details: El) -> El {
    let look = &w.look;
    if !profile.connections.is_empty() {
        details = details.child(
            text(tr("Connections"))
                .font(type_::HEADING)
                .color(look.muted),
        );
        for conn in &profile.connections {
            let label = format!("{} — {}", conn.kind, conn.name);
            let mut item = row()
                .w_full()
                .px(8.0)
                .py(6.0)
                .radius(6.0)
                .fill(look.raised)
                .child(text(label).font(type_::SMALL).color(look.text).truncate());
            if let Some(url) = conn.url.clone() {
                item = item
                    .role("button")
                    .label(&conn.name)
                    .focusable(true)
                    .hover(look.hover)
                    .on_press(move |w: &mut Window| w.leaving = Some(url.clone()));
            }
            details = details.child(item);
        }
    }
    if !profile.servers.is_empty() {
        details = details.child(
            text(tr("Mutual Servers"))
                .font(type_::HEADING)
                .color(look.muted),
        );
        for server in &profile.servers {
            let id = server.id.clone();
            let icon = w
                .icon(server.icon.as_deref(), 22.0, 6.0)
                .unwrap_or_else(|| initials(look, &server.name, 22.0));
            details = details.child(
                row()
                    .key(format!("profile/server/{}", server.id))
                    .role("button")
                    .label(&server.name)
                    .focusable(true)
                    .w_full()
                    .px(6.0)
                    .py(4.0)
                    .gap(8.0)
                    .items_center()
                    .radius(6.0)
                    .hover(look.hover)
                    .child(icon)
                    .child(
                        text(&server.name)
                            .font(type_::SMALL)
                            .color(look.text)
                            .truncate(),
                    )
                    .on_press(move |w: &mut Window| {
                        w.dispatch(Action::CloseProfile);
                        w.dispatch(Action::Navigate(Navigation::Server(id.clone())));
                    }),
            );
        }
    }
    if !profile.friends.is_empty() {
        details = details.child(
            text(tr("Mutual Friends"))
                .font(type_::HEADING)
                .color(look.muted),
        );
        for friend in &profile.friends {
            let id = friend.id.clone();
            let icon = w
                .icon(friend.avatar.as_deref(), 22.0, 11.0)
                .unwrap_or_else(|| initials(look, &friend.name, 22.0));
            details = details.child(
                row()
                    .key(format!("profile/friend/{}", friend.id))
                    .role("button")
                    .label(&friend.name)
                    .focusable(true)
                    .w_full()
                    .px(6.0)
                    .py(4.0)
                    .gap(8.0)
                    .items_center()
                    .radius(6.0)
                    .hover(look.hover)
                    .child(icon)
                    .child(
                        text(&friend.name)
                            .font(type_::SMALL)
                            .color(look.text)
                            .truncate(),
                    )
                    .on_press(move |w: &mut Window| {
                        w.dispatch(Action::ShowFriendProfile {
                            user: id.clone(),
                            large: false,
                        });
                    }),
            );
        }
    }
    details
}

fn note_editor(w: &Window, user: &str, details: El) -> El {
    let look = &w.look;
    let id = user.to_owned();
    details
        .child(
            text(tr("Note (only visible to you)"))
                .font(type_::HEADING)
                .color(look.muted),
        )
        .child(
            text_input(&w.profile_note, type_::SMALL)
                .key("profile/note")
                .label(tr("Note"))
                .placeholder(tr("Note"), look.faint)
                .w_full()
                .padding(8.0)
                .fill(look.field)
                .radius(6.0)
                .color(look.text)
                .on_edit(|w: &mut Window| &mut w.profile_note)
                .on_submit(|w: &mut Window, _| w.save_profile_note()),
        )
        .child(small_button(
            look,
            "profile/note-save",
            tr("Save"),
            Kind::Plain,
            move |w| {
                let note = w.profile_note.text.clone();
                w.profile_note_saved.clone_from(&note);
                w.dispatch(Action::SaveNote {
                    user: id.clone(),
                    note,
                });
            },
        ))
}

impl Window {
    pub fn sync_profile_note(&mut self) {
        let current = self
            .client
            .state()
            .profile
            .as_ref()
            .map(|view| (view.profile.id.clone(), view.profile.note.clone()));
        match current {
            Some((id, note)) => {
                if self.profile_note_user.as_deref() != Some(id.as_str()) {
                    self.profile_note_user = Some(id);
                    self.profile_note_saved.clone_from(&note);
                    self.profile_note = TextEdit::new(note);
                    self.profile_confirm = None;
                } else if note != self.profile_note_saved
                    && self.profile_note.text == self.profile_note_saved
                {
                    self.profile_note_saved.clone_from(&note);
                    self.profile_note.replace_text(note);
                }
            }
            None => {
                self.profile_note_user = None;
                self.profile_note_saved.clear();
                self.profile_confirm = None;
            }
        }
    }

    pub fn save_profile_note(&mut self) {
        let Some(user) = self.profile_note_user.clone() else {
            return;
        };
        if self.profile_note.text != self.profile_note_saved {
            let note = self.profile_note.text.clone();
            self.profile_note_saved.clone_from(&note);
            self.dispatch(Action::SaveNote { user, note });
        }
    }
}
