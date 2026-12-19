//! Select Friends: the popover from the header that adds friends to a DM,
//! or makes a group of a one-to-one DM.

use rune::{Align, El, ScrollSpec, col, el, row, text, text_input};
use yapfast_core::{
    application::{Action, AppState},
    chat::Presence,
    i18n::{self, tr},
};

use super::modal;
use crate::{
    look::type_,
    view::kit::{Kind, avatar, button},
    window::Window,
};

/// Whether Select Friends shows for the open conversation.
pub(crate) fn open(state: &AppState) -> bool {
    state
        .add_people
        .as_ref()
        .is_some_and(|picker| state.selected.as_ref() == Some(&picker.room))
}

/// Keeps the picker's query in step with the core's.
pub(crate) fn sync(w: &mut Window) -> bool {
    let shown = open(w.client.state());
    let ui = &mut w.areas.chrome;
    if !shown {
        if ui.people_open {
            ui.people_open = false;
            ui.people_query = rune::TextEdit::new("");
            ui.people_told.clear();
            return true;
        }
        return false;
    }
    if !ui.people_open {
        ui.people_open = true;
        return true;
    }
    if ui.people_query.text != ui.people_told {
        let query = ui.people_query.text.clone();
        ui.people_told.clone_from(&query);
        w.dispatch(Action::AddPeopleQuery(query));
        return true;
    }
    false
}

/// The header's button that opens it, for a Discord DM this account may
/// add people to.
pub(crate) fn header_button(w: &Window) -> Option<El> {
    let state = w.client.state();
    let room = state.selected_room()?;
    if !(state.discord_online && room.direct && state.dm_that(|can| can.group_dms).is_some()) {
        return None;
    }
    let label = if room.person.is_some() {
        tr("Add friends to DM")
    } else {
        tr("Add friends to the group")
    };
    let look = &w.look;
    let shown = open(state);
    Some(
        row()
            .key("people/toggle")
            .role("button")
            .label(label)
            .help(label)
            .focusable(true)
            .px(10.0)
            .h(30.0)
            .center()
            .radius(6.0)
            .fill(if shown { look.active } else { look.chat })
            .hover(look.hover)
            .child(text("👤+").font(type_::SMALL).color(look.secondary))
            .on_press(move |w: &mut Window| {
                if open(w.client.state()) {
                    w.dispatch(Action::CloseAddPeople);
                } else {
                    w.dispatch(Action::OpenAddPeople);
                }
            }),
    )
}

pub(crate) fn popover(w: &Window) -> Option<El> {
    let state = w.client.state();
    let picker = state.add_people.as_ref().filter(|_| open(state))?;
    let look = &w.look;
    let room = state.group_room();
    let chosen = picker.chosen.len();
    let left = room.saturating_sub(chosen);
    let detail = match left {
        0 => tr("This group has no room for more.").to_owned(),
        left => i18n::trn(
            "You can add {n} more friend.",
            "You can add {n} more friends.",
            left,
        ),
    };
    let field = text_input(&w.areas.chrome.people_query, type_::ROW)
        .key("people/query")
        .label(tr("Type the name of a friend"))
        .placeholder(tr("Type the name of a friend"), look.faint)
        .align_y(Align::Center)
        .color(look.text)
        .w_full()
        .h(36.0)
        .px(10.0)
        .radius(6.0)
        .fill(look.field)
        .on_edit(|w: &mut Window| &mut w.areas.chrome.people_query);
    let friends = state.addable_friends();
    let mut list = col().w_full().gap(2.0);
    for friend in &friends {
        let picked = picker.chosen.contains(&friend.id);
        let can_choose = !picker.adding && (picked || chosen < room);
        let id = friend.id.clone();
        let mut item = row()
            .key(format!("people/friend/{}", friend.id))
            .role("button")
            .label(&friend.name)
            .w_full()
            .h(44.0)
            .px(8.0)
            .gap(12.0)
            .items_center()
            .radius(6.0)
            .child(avatar(
                w,
                friend.avatar.as_deref(),
                &friend.name,
                32.0,
                friend.presence.filter(|p| *p != Presence::Offline),
                look.raised,
            ))
            .child(
                text(friend.name.clone())
                    .font(type_::ROW)
                    .color(if can_choose || picked {
                        look.text
                    } else {
                        look.faint
                    })
                    .grow(1.0)
                    .truncate(),
            )
            .child(
                text(if picked { "☑" } else { "☐" })
                    .font(type_::ROW)
                    .color(look.secondary),
            );
        if can_choose {
            item = item
                .focusable(true)
                .hover(look.hover)
                .on_press(move |w: &mut Window| w.dispatch(Action::ChoosePerson(id.clone())));
        }
        list = list.child(item);
    }
    if friends.is_empty() {
        list = list.child(
            text(if picker.query.is_empty() {
                tr("All your friends are here already.")
            } else {
                tr("No friends match.")
            })
            .key("people/none")
            .font(type_::ROW)
            .color(look.secondary)
            .padding(8.0),
        );
    }
    let label = if picker.adding {
        tr("Adding...")
    } else if state.one_to_one().is_some() {
        tr("Create Group DM")
    } else {
        tr("Add to Group")
    };
    let go = (chosen > 0 && !picker.adding).then_some(
        (|w: &mut Window| {
            w.dispatch(Action::AddPeople);
        }) as fn(&mut Window),
    );
    let mut card = col()
        .key("people/popover")
        .w(440.0)
        .max_h(520.0)
        .padding(12.0)
        .gap(8.0)
        .radius(10.0)
        .fill(look.raised)
        .child(
            text(tr("Select Friends"))
                .font(type_::TITLE)
                .color(look.text),
        )
        .child(text(detail).font(type_::SMALL).color(look.secondary))
        .child(field)
        .child(
            col()
                .w_full()
                .h(260.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        );
    if let Some(error) = &picker.error {
        card = card.child(
            text(error.clone())
                .font(type_::SMALL)
                .color(look.danger)
                .wrap(),
        );
    }
    card = card.child(button(look, "people/add", label, Kind::Primary, go));
    Some(
        el().w_full()
            .h_full()
            .absolute(0.0, 0.0)
            .child(
                el().key("people/backdrop")
                    .w_full()
                    .h_full()
                    .absolute(0.0, 0.0)
                    .on_press(|w: &mut Window| w.dispatch(Action::CloseAddPeople)),
            )
            .child(modal::top_right(card)),
    )
}
