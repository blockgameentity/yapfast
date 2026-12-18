//! Server Settings > Emoji and Stickers: slot counts, static/animated emoji
//! lists with inline rename and upload dialog, and boost-level sticker cards
//! with upload/edit dialog.

use rune::{El, col, el, row, text};
use yapfast_core::{
    application::{
        Action, EmojiInput, EmojiPage, LEVEL_BOOSTS, ServerSettings, StickerInput, StickersPage,
    },
    chat::{ServerEmoji, ServerPicture, ServerSticker},
    i18n::{fill, tr},
};

use super::{form, over};
use crate::{
    look::{Look, type_},
    view::kit::{Kind, button, small_button},
    window::Window,
};

pub fn emoji(w: &Window, core: &ServerSettings, page: &EmojiPage) -> El {
    let look = &w.look;
    let rules = w.client.app.expression_rules(&core.server);
    let can_upload = rules.manage || rules.create;
    let slots = page.slots();
    let static_count = page.count(false);
    let animated_count = page.count(true);

    let mut header = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(form::title(look, tr("Emoji")))
        .child(el().grow(1.0));
    if can_upload {
        header = header.child(small_button(
            look,
            "server-settings/emoji/upload",
            tr("Upload Emoji"),
            Kind::Primary,
            |w| w.pick_server_picture(ServerPicture::Emoji),
        ));
    }

    let mut body = col().w_full().gap(20.0).child(header).child(form::note(
        look,
        tr("Custom emoji can be PNG, JPEG, WebP, or GIF. Animated emoji use separate slots."),
    ));

    let statics: Vec<&ServerEmoji> = page.emojis.iter().filter(|e| !e.animated).collect();
    let animated: Vec<&ServerEmoji> = page.emojis.iter().filter(|e| e.animated).collect();

    body = body.child(emoji_group(
        w,
        look,
        &fill(
            tr("Emoji — {0} slots available"),
            &[&slots.saturating_sub(static_count)],
        ),
        &statics,
        &rules,
    ));
    body = body.child(emoji_group(
        w,
        look,
        &fill(
            tr("Animated Emoji — {0} slots available"),
            &[&slots.saturating_sub(animated_count)],
        ),
        &animated,
        &rules,
    ));
    body
}

fn emoji_group(
    w: &Window,
    look: &Look,
    heading: &str,
    items: &[&ServerEmoji],
    rules: &yapfast_core::application::ExpressionRules<'_>,
) -> El {
    let mut section = col().w_full().gap(8.0).child(form::heading(look, heading));
    if items.is_empty() {
        return section.child(form::note(look, tr("None yet.")));
    }
    for item in items {
        let uploader = item.user.as_ref().map(|u| u.id.as_str());
        let editable = rules.may_change(uploader);
        let icon = w
            .icon(Some(&item.picture), 32.0, 4.0)
            .unwrap_or_else(|| el().size(32.0, 32.0).radius(4.0).fill(look.field));
        let mut r = row()
            .key(format!("server-settings/emoji/{}", item.id))
            .w_full()
            .padding(8.0)
            .gap(10.0)
            .items_center()
            .radius(6.0)
            .fill(look.rail)
            .child(icon);
        if editable {
            let id_save = item.id.clone();
            let id_del = item.id.clone();
            let id_find = item.id.clone();
            let edit = w
                .server_settings_ui
                .emoji_renames
                .get(&item.id)
                .map(|t| &t.edit);
            if let Some(edit) = edit {
                let mut input = rune::text_input(edit, type_::ROW)
                    .key(format!("server-settings/emoji/{}/name", item.id))
                    .label(tr("Emoji name"))
                    .color(look.text)
                    .grow(1.0)
                    .h(32.0)
                    .px(8.0)
                    .radius(4.0)
                    .fill(look.field);
                let id_edit = id_find;
                input = input.on_edit(move |w: &mut Window| {
                    &mut w
                        .server_settings_ui
                        .emoji_renames
                        .entry(id_edit.clone())
                        .or_default()
                        .edit
                });
                r = r.child(input);
            } else {
                r = r.child(
                    text(format!(":{}:", item.name))
                        .font(type_::ROW)
                        .color(look.text)
                        .grow(1.0)
                        .truncate(),
                );
            }
            if !item.available {
                r = r.child(text(tr("Unavailable")).font(type_::SMALL).color(look.muted));
            }
            r = r
                .child(small_button(
                    look,
                    format!("server-settings/emoji/{}/rename", item.id),
                    tr("Save"),
                    Kind::Plain,
                    move |w| {
                        let name = w
                            .server_settings_ui
                            .emoji_renames
                            .get(&id_save)
                            .map(|t| t.edit.text.clone())
                            .unwrap_or_default();
                        w.dispatch(Action::Emoji(EmojiInput::Rename {
                            id: id_save.clone(),
                            name,
                        }));
                    },
                ))
                .child(small_button(
                    look,
                    format!("server-settings/emoji/{}/delete", item.id),
                    tr("Delete"),
                    Kind::Danger,
                    move |w| w.dispatch(Action::Emoji(EmojiInput::Delete(id_del.clone()))),
                ));
        } else {
            r = r.child(
                text(format!(":{}:", item.name))
                    .font(type_::ROW)
                    .color(look.text)
                    .grow(1.0)
                    .truncate(),
            );
            if !item.available {
                r = r.child(text(tr("Unavailable")).font(type_::SMALL).color(look.muted));
            }
        }
        section = section.child(r);
    }
    section
}

pub fn emoji_upload_dialog(w: &Window, page: &EmojiPage) -> El {
    let look = &w.look;
    let Some(upload) = &page.upload else {
        return el();
    };
    let mut card = col()
        .key("server-settings/emoji-upload-dialog")
        .w(420.0)
        .padding(20.0)
        .gap(14.0)
        .radius(10.0)
        .fill(look.raised)
        .child(form::heading(look, tr("Upload Emoji")))
        .child(form::field(
            look,
            &w.server_settings_ui.emoji_upload_name.edit,
            "server-settings/emoji-upload/name",
            tr("Emoji Name"),
            tr("emoji_name"),
            |w| &mut w.server_settings_ui.emoji_upload_name.edit,
        ));
    if let Some(error) = &upload.error {
        card = card.child(form::error(look, error));
    }
    card = card.child(
        row()
            .w_full()
            .gap(8.0)
            .child(el().grow(1.0))
            .child(button(
                look,
                "server-settings/emoji-upload/cancel",
                tr("Cancel"),
                Kind::Plain,
                Some(|w| w.dispatch(Action::Emoji(EmojiInput::Cancel))),
            ))
            .child(button(
                look,
                "server-settings/emoji-upload/finish",
                if upload.saving {
                    tr("Uploading...")
                } else {
                    tr("Upload")
                },
                Kind::Primary,
                (!upload.saving).then_some(|w: &mut Window| {
                    w.dispatch(Action::Emoji(EmojiInput::Finish));
                }),
            )),
    );
    over(look, card)
}

pub fn stickers(w: &Window, core: &ServerSettings, page: &StickersPage) -> El {
    let look = &w.look;
    let rules = w.client.app.expression_rules(&core.server);
    let can_upload = (rules.manage || rules.create) && !page.full();

    let mut header = row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(form::title(look, tr("Stickers")))
        .child(el().grow(1.0));
    if can_upload {
        header = header.child(small_button(
            look,
            "server-settings/stickers/upload",
            tr("Upload Sticker"),
            Kind::Primary,
            |w| w.dispatch(Action::Stickers(StickerInput::Upload)),
        ));
    }

    let mut body = col().w_full().gap(20.0).child(header).child(form::note(
        look,
        &fill(
            tr("{0} / {1} sticker slots used"),
            &[&page.stickers.len(), &page.slots()],
        ),
    ));

    for card in page.cards() {
        let heading = if card.level == 0 {
            fill(
                tr("Free Slots ({0}/{1})"),
                &[&card.stickers.len(), &card.slots],
            )
        } else {
            fill(
                tr("Level {0} ({1} boosts) — {2}/{3}"),
                &[
                    &card.level,
                    &LEVEL_BOOSTS[card.level],
                    &card.stickers.len(),
                    &card.slots,
                ],
            )
        };
        let mut group = col()
            .w_full()
            .padding(12.0)
            .gap(8.0)
            .radius(8.0)
            .fill(look.rail)
            .child(form::heading(look, &heading));
        if !card.unlocked {
            group = group.child(form::note(
                look,
                tr("Boost the server to unlock these sticker slots."),
            ));
        } else if card.stickers.is_empty() {
            group = group.child(form::note(look, tr("No stickers in this tier.")));
        } else {
            for sticker in card.stickers {
                group = group.child(sticker_row(w, look, sticker, &rules));
            }
        }
        body = body.child(group);
    }
    body
}

fn sticker_row(
    w: &Window,
    look: &Look,
    sticker: &ServerSticker,
    rules: &yapfast_core::application::ExpressionRules<'_>,
) -> El {
    let editable = rules.may_change(sticker.user_id.as_deref());
    let preview = sticker
        .picture
        .as_deref()
        .and_then(|url| w.icon(Some(url), 40.0, 6.0))
        .unwrap_or_else(|| {
            row()
                .size(40.0, 40.0)
                .radius(6.0)
                .fill(look.field)
                .center()
                .child(text("★").font(type_::ROW).color(look.muted))
        });
    let mut r = row()
        .key(format!("server-settings/sticker/{}", sticker.id))
        .w_full()
        .padding(8.0)
        .gap(10.0)
        .items_center()
        .radius(6.0)
        .fill(look.chat)
        .child(preview)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(sticker.form.name.clone())
                        .font(type_::NAME)
                        .color(look.text)
                        .truncate(),
                )
                .child(
                    text(if sticker.form.description.is_empty() {
                        sticker.form.tags.clone()
                    } else {
                        format!("{} · {}", sticker.form.tags, sticker.form.description)
                    })
                    .font(type_::SMALL)
                    .color(look.muted)
                    .truncate(),
                ),
        );
    if editable {
        let edit_id = sticker.id.clone();
        let del_id = sticker.id.clone();
        r = r
            .child(small_button(
                look,
                format!("server-settings/sticker/{}/edit", sticker.id),
                tr("Edit"),
                Kind::Plain,
                move |w| w.dispatch(Action::Stickers(StickerInput::Edit(edit_id.clone()))),
            ))
            .child(small_button(
                look,
                format!("server-settings/sticker/{}/delete", sticker.id),
                tr("Delete"),
                Kind::Danger,
                move |w| w.dispatch(Action::Stickers(StickerInput::Delete(del_id.clone()))),
            ));
    }
    r
}

pub fn sticker_dialog(w: &Window, page: &StickersPage) -> El {
    let look = &w.look;
    let Some(draft) = &page.draft else {
        return el();
    };
    let editing = draft.editing.is_some();
    let title = if editing {
        tr("Edit Sticker")
    } else {
        tr("Upload Sticker")
    };
    let mut card = col()
        .key("server-settings/sticker-dialog")
        .w(460.0)
        .padding(20.0)
        .gap(12.0)
        .radius(10.0)
        .fill(look.raised)
        .child(form::heading(look, title));
    if !editing {
        let picked = if draft.file_name.is_empty() {
            tr("No file chosen")
        } else {
            draft.file_name.as_str()
        };
        card = card.child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(small_button(
                    look,
                    "server-settings/sticker-dialog/pick",
                    tr("Browse"),
                    Kind::Plain,
                    |w| w.pick_server_picture(ServerPicture::Sticker),
                ))
                .child(
                    text(picked.to_owned())
                        .font(type_::SMALL)
                        .color(look.muted)
                        .grow(1.0)
                        .truncate(),
                ),
        );
    }
    card = card
        .child(form::field(
            look,
            &w.server_settings_ui.sticker_name.edit,
            "server-settings/sticker-dialog/name",
            tr("Sticker Name"),
            tr("Give your sticker a name"),
            |w| &mut w.server_settings_ui.sticker_name.edit,
        ))
        .child(form::field(
            look,
            &w.server_settings_ui.sticker_tags.edit,
            "server-settings/sticker-dialog/tags",
            tr("Related Emoji"),
            tr("e.g. wave or 👋"),
            |w| &mut w.server_settings_ui.sticker_tags.edit,
        ))
        .child(form::field(
            look,
            &w.server_settings_ui.sticker_desc.edit,
            "server-settings/sticker-dialog/description",
            tr("Description"),
            tr("Describe the sticker (optional)"),
            |w| &mut w.server_settings_ui.sticker_desc.edit,
        ));
    if let Some(error) = &draft.error {
        card = card.child(form::error(look, error));
    }
    let ready = draft.ready();
    card = card.child(
        row()
            .w_full()
            .gap(8.0)
            .child(el().grow(1.0))
            .child(button(
                look,
                "server-settings/sticker-dialog/cancel",
                tr("Cancel"),
                Kind::Plain,
                Some(|w| w.dispatch(Action::Stickers(StickerInput::Cancel))),
            ))
            .child(button(
                look,
                "server-settings/sticker-dialog/save",
                if draft.saving {
                    tr("Saving...")
                } else {
                    tr("Save")
                },
                Kind::Primary,
                ready.then_some(|w: &mut Window| {
                    w.dispatch(Action::Stickers(StickerInput::Save));
                }),
            )),
    );
    over(look, card)
}
