//! Server Discovery screen (`DmScreen::Discover`) and Browse Channels screen
//! (`AppState::browse`) for Community servers.

use rune::{Align, El, ScrollSpec, TextEdit, col, row, text, text_input};
use yapfast_core::{
    application::{Action, DiscoverState},
    chat::DiscoverableServer,
    i18n::tr,
};

use super::kit::{Kind, initials, line, small_button};
use crate::{look::type_, window::Window};

const CATEGORIES: &[(u32, &str)] = &[
    (0, "All"),
    (1, "Gaming"),
    (2, "Music"),
    (3, "Entertainment"),
    (5, "Science & Tech"),
    (6, "Education"),
];

/// Window-local search field state for Server Discovery.
pub struct DiscoverUi {
    pub query: TextEdit,
    told_query: String,
}

impl Default for DiscoverUi {
    fn default() -> Self {
        Self {
            query: TextEdit::new(""),
            told_query: String::new(),
        }
    }
}

impl Window {
    pub(crate) fn sync_discover(&mut self) {
        if self.client.state().discover.is_some()
            && self.discover_ui.query.text != self.discover_ui.told_query
        {
            let q = self.discover_ui.query.text.clone();
            self.discover_ui.told_query.clone_from(&q);
            self.client.dispatch(Action::DiscoverQuery(q));
        }
    }
}

/// Main-area Server Discovery screen.
pub fn discover_view(w: &Window, discover: &DiscoverState) -> El {
    let look = &w.look;
    let header = row()
        .key("discover/header")
        .w_full()
        .h(48.0)
        .px(16.0)
        .gap(12.0)
        .items_center()
        .child(
            text(tr("Discover"))
                .font(type_::TITLE)
                .color(look.text)
                .grow(1.0),
        )
        .child(
            text_input(&w.discover_ui.query, type_::SMALL)
                .key("discover/search")
                .label(tr("Search"))
                .placeholder("Explore communities…", look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .w(240.0)
                .h(30.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.discover_ui.query)
                .on_submit(|w: &mut Window, _| {
                    w.sync_discover();
                    w.dispatch(Action::DiscoverSearch);
                }),
        );

    let mut cats = row().w_full().px(16.0).py(10.0).gap(6.0).wrap();
    for &(id, label) in CATEGORIES {
        cats = cats.child(small_button(
            look,
            format!("discover/cat/{id}"),
            label,
            if discover.category == id {
                Kind::Primary
            } else {
                Kind::Plain
            },
            move |w| w.dispatch(Action::DiscoverCategory(id)),
        ));
    }

    let mut content = col().w_full().padding(16.0).gap(10.0);
    if let Some(err) = &discover.error {
        content = content.child(text(err.clone()).font(type_::ROW).color(look.danger));
    } else if discover.loading && discover.guilds.is_empty() {
        content = content.child(
            text("Loading communities…")
                .font(type_::ROW)
                .color(look.muted),
        );
    } else if discover.guilds.is_empty() {
        content = content.child(
            text("No communities found.")
                .font(type_::ROW)
                .color(look.muted),
        );
    } else {
        for guild in &discover.guilds {
            content = content.child(guild_card(w, guild));
        }
        if (discover.guilds.len() as u64) < discover.total && !discover.loading {
            content = content.child(small_button(
                look,
                "discover/more",
                "Load more",
                Kind::Plain,
                |w| w.dispatch(Action::DiscoverMore),
            ));
        }
    }

    col()
        .key("discover/screen")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(look.chat)
        .child(header)
        .child(line(look))
        .child(cats)
        .child(line(look))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(content),
        )
}

fn guild_card(w: &Window, guild: &DiscoverableServer) -> El {
    let look = &w.look;
    let id = guild.id.clone();
    let badge = if guild.verified {
        "Verified"
    } else if guild.partnered {
        "Partnered"
    } else {
        ""
    };
    let mut title_row = row().gap(8.0).items_center().child(
        text(guild.name.clone())
            .font(type_::NAME)
            .color(look.text)
            .truncate(),
    );
    if !badge.is_empty() {
        title_row = title_row.child(text(badge).font(type_::SMALL).color(look.accent));
    }
    let icon = w
        .icon(guild.icon.as_deref(), 40.0, 12.0)
        .unwrap_or_else(|| initials(look, &guild.name, 40.0));
    row()
        .key(format!("discover/guild/{}", guild.id))
        .role("button")
        .label(&guild.name)
        .focusable(true)
        .w_full()
        .padding(12.0)
        .gap(12.0)
        .items_center()
        .radius(10.0)
        .fill(look.raised)
        .hover(look.hover)
        .on_press(move |w: &mut Window| w.dispatch(Action::OpenDiscoveredServer(id.clone())))
        .child(icon)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(title_row)
                .child(
                    text(guild.description.clone())
                        .font(type_::SMALL)
                        .color(look.secondary)
                        .truncate(),
                )
                .child(
                    text(format!(
                        "{} Online · {} Members",
                        guild.online, guild.members
                    ))
                    .font(type_::SMALL)
                    .color(look.muted),
                ),
        )
}
