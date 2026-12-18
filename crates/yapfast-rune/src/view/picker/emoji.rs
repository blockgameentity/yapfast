//! Emoji tab inside the Expression Picker: search box, Favorites, Frequently
//! Used, each server's custom emoji grid (using `AppState::pictures` bitmaps),
//! and Unicode emoji groups.

use rune::{Align, El, Tx, col, row, text, text_input};
use yapfast_core::{
    application::Action,
    chat::{CustomEmoji, EmojiSet},
    emoji as names,
    i18n::tr,
};

use crate::{
    look::{Look, type_},
    pictures,
    window::Window,
};

const UNICODE_GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "Smileys",
        &[
            ("😀", "grinning"),
            ("😂", "joy"),
            ("🥹", "holding back tears"),
            ("😊", "blush"),
            ("😍", "heart eyes"),
            ("😎", "sunglasses"),
            ("🤔", "thinking"),
            ("😅", "sweat smile"),
            ("😭", "sob"),
            ("😡", "angry"),
            ("😴", "sleeping"),
            ("🤯", "mind blown"),
            ("🥳", "partying"),
            ("😇", "innocent"),
            ("🙃", "upside down"),
            ("🫡", "salute"),
        ],
    ),
    (
        "Gestures & Hearts",
        &[
            ("👍", "thumbsup"),
            ("👎", "thumbsdown"),
            ("👋", "wave"),
            ("👏", "clap"),
            ("🙏", "pray"),
            ("🤝", "handshake"),
            ("💪", "muscle"),
            ("👀", "eyes"),
            ("❤️", "heart"),
            ("🧡", "orange heart"),
            ("💛", "yellow heart"),
            ("💚", "green heart"),
            ("💙", "blue heart"),
            ("💜", "purple heart"),
            ("💔", "broken heart"),
            ("💯", "100"),
        ],
    ),
    (
        "Objects & Symbols",
        &[
            ("🔥", "fire"),
            ("🎉", "tada"),
            ("✨", "sparkles"),
            ("⭐", "star"),
            ("🚀", "rocket"),
            ("💡", "bulb"),
            ("📌", "pushpin"),
            ("🎵", "music"),
            ("☕", "coffee"),
            ("🍕", "pizza"),
            ("✅", "check"),
            ("❌", "cross"),
            ("⚠️", "warning"),
            ("❓", "question"),
            ("💬", "speech"),
            ("🧵", "thread"),
        ],
    ),
];

pub fn view(w: &Window) -> (El, El) {
    let look = &w.look;
    let state = w.client.state();
    let search = text_input(&w.picker.emoji_query, type_::ROW)
        .key("picker/emoji/search")
        .label(tr("Search emoji"))
        .placeholder(tr("Search emoji"), look.faint)
        .align_y(Align::Center)
        .color(look.text)
        .w_full()
        .h(34.0)
        .px(10.0)
        .radius(6.0)
        .fill(look.field)
        .on_edit(|w: &mut Window| &mut w.picker.emoji_query);

    let query = w.picker.emoji_query.text.trim().to_ascii_lowercase();
    let mut sections = col().w_full().gap(12.0);

    // Favorites
    let favorites = &state.discord_emojis.favorites;
    if query.is_empty() && !favorites.is_empty() {
        let mut grid = row().w_full().gap(4.0).wrap();
        for key in favorites.iter().take(24) {
            if let Some(glyph) = names::unicode_glyph(key) {
                grid = grid.child(unicode_tile(look, glyph, glyph, true, true));
            }
        }
        sections = sections.child(section(look, tr("Favorites"), grid));
    }

    // Server custom emoji sets
    let sets: Vec<EmojiSet> = w.client.app.emoji_sets();
    for set in &sets {
        let filtered: Vec<&CustomEmoji> = set
            .emoji
            .iter()
            .filter(|e| query.is_empty() || e.text.to_ascii_lowercase().contains(&query))
            .collect();
        if filtered.is_empty() {
            continue;
        }
        let mut grid = row().w_full().gap(6.0).wrap();
        for emoji in filtered {
            let key = names::custom_key(emoji);
            let is_fav = favorites.iter().any(|f| f == &key);
            let pic = state
                .pictures
                .get(&emoji.picture)
                .and_then(|p| pictures::image(p));
            grid = grid.child(custom_tile(look, emoji, key, is_fav, pic));
        }
        sections = sections.child(section(look, &set.server, grid));
    }

    // Unicode groups
    for &(group_name, items) in UNICODE_GROUPS {
        let matches: Vec<(&str, &str)> = items
            .iter()
            .copied()
            .filter(|(glyph, name)| {
                query.is_empty() || glyph.contains(&query) || name.contains(&query)
            })
            .collect();
        if matches.is_empty() {
            continue;
        }
        let mut grid = row().w_full().gap(4.0).wrap();
        for (glyph, name) in matches {
            let is_fav = favorites.iter().any(|f| f == glyph);
            grid = grid.child(unicode_tile(look, glyph, name, is_fav, false));
        }
        sections = sections.child(section(look, group_name, grid));
    }

    (search, sections)
}

fn section(look: &Look, title: &str, body: El) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(
            text(title.to_owned())
                .font(type_::HEADING)
                .color(look.muted),
        )
        .child(body)
}

fn unicode_tile(look: &Look, glyph: &'static str, name: &str, is_fav: bool, fav_sec: bool) -> El {
    let prefix = if fav_sec { "fav" } else { "uni" };
    let fav_key = glyph.to_owned();
    row()
        .key(format!("picker/emoji/{prefix}/{name}"))
        .gap(2.0)
        .items_center()
        .radius(6.0)
        .fill(look.raised)
        .child(
            row()
                .role("button")
                .label(name)
                .focusable(true)
                .size(38.0, 38.0)
                .center()
                .radius(6.0)
                .hover(look.hover)
                .on_press(move |w: &mut Window, tx: &mut Tx| {
                    w.insert_emoji_text(glyph);
                    w.close_picker();
                    tx.focus_when_shown("composer", false);
                })
                .child(text(glyph).font(type_::TITLE).color(look.text)),
        )
        .child(
            row()
                .key(format!("picker/emoji/star/{prefix}/{name}"))
                .role("button")
                .label(if is_fav {
                    tr("Remove from Favorites")
                } else {
                    tr("Add to Favorites")
                })
                .focusable(true)
                .size(18.0, 38.0)
                .center()
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::FavoriteEmoji(fav_key.clone()));
                })
                .child(
                    text(if is_fav { "★" } else { "☆" })
                        .font(type_::SMALL)
                        .color(if is_fav { look.accent } else { look.faint }),
                ),
        )
}

fn custom_tile(look: &Look, emoji: &CustomEmoji, key: String, is_fav: bool, pic: Option<El>) -> El {
    let insert = names::composer_text(&key);
    let fav_key = key;
    let label = emoji.text.clone();
    let face = match pic {
        Some(img) => img.size(32.0, 32.0).radius(4.0).label(&label),
        None => text(if emoji.usable {
            label.clone()
        } else {
            format!("🔒 {label}")
        })
        .font(type_::SMALL)
        .color(if emoji.usable { look.text } else { look.muted })
        .truncate(),
    };
    row()
        .key(format!("picker/emoji/custom/{}", emoji.id))
        .h(40.0)
        .px(6.0)
        .gap(4.0)
        .items_center()
        .radius(6.0)
        .fill(look.raised)
        .child(
            row()
                .role("button")
                .label(&label)
                .focusable(true)
                .h(36.0)
                .px(4.0)
                .center()
                .radius(6.0)
                .hover(look.hover)
                .on_press(move |w: &mut Window, tx: &mut Tx| {
                    w.insert_emoji_text(&insert);
                    w.close_picker();
                    tx.focus_when_shown("composer", false);
                })
                .child(face),
        )
        .child(
            row()
                .key(format!("picker/emoji/custom-star/{}", emoji.id))
                .role("button")
                .label(if is_fav {
                    tr("Remove from Favorites")
                } else {
                    tr("Add to Favorites")
                })
                .focusable(true)
                .size(18.0, 36.0)
                .center()
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::FavoriteEmoji(fav_key.clone()));
                })
                .child(
                    text(if is_fav { "★" } else { "☆" })
                        .font(type_::SMALL)
                        .color(if is_fav { look.accent } else { look.faint }),
                ),
        )
}
