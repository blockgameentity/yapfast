//! Discord forum channel view: search bar, tag filters, sort/view controls,
//! inline "New Post" form, and active/archived post cards.

use rune::{Align, El, ScrollSpec, TextEdit, col, row, text, text_input};
use yapfast_core::{
    application::{Action, ForumPost, ForumView, NewPost},
    chat::ChatRoom,
    i18n::tr,
};

use super::kit::{Kind, button, line, small_button};
use crate::{
    look::{Look, type_},
    window::Window,
};

/// UI state for the forum search box and inline "New Post" form.
pub struct ForumUi {
    pub search: TextEdit,
    pub post_title: TextEdit,
    pub post_body: TextEdit,
    post_room: Option<String>,
    told_title: String,
    told_body: String,
}

impl Default for ForumUi {
    fn default() -> Self {
        Self {
            search: TextEdit::new(""),
            post_title: TextEdit::new(""),
            post_body: TextEdit::new(""),
            post_room: None,
            told_title: String::new(),
            told_body: String::new(),
        }
    }
}

impl Window {
    pub(crate) fn sync_forum(&mut self) {
        let form = self
            .client
            .state()
            .new_post()
            .map(|p| (p.room.clone(), p.title.clone(), p.body.clone()));
        match form {
            None => {
                if self.forum_ui.post_room.take().is_some() {
                    self.forum_ui.post_title = TextEdit::new("");
                    self.forum_ui.post_body = TextEdit::new("");
                    self.forum_ui.told_title.clear();
                    self.forum_ui.told_body.clear();
                }
            }
            Some((room, title, body)) => {
                if self.forum_ui.post_room.as_deref() != Some(room.as_str()) {
                    self.forum_ui.post_room = Some(room);
                    self.forum_ui.post_title = TextEdit::new(title.clone());
                    self.forum_ui.post_body = TextEdit::new(body.clone());
                    self.forum_ui.told_title = title;
                    self.forum_ui.told_body = body;
                } else {
                    let title_changed = self.forum_ui.post_title.text != self.forum_ui.told_title;
                    let body_changed = self.forum_ui.post_body.text != self.forum_ui.told_body;
                    if title_changed || body_changed {
                        let next_title = title_changed.then(|| {
                            self.forum_ui
                                .told_title
                                .clone_from(&self.forum_ui.post_title.text);
                            self.forum_ui.told_title.clone()
                        });
                        let next_body = body_changed.then(|| {
                            self.forum_ui
                                .told_body
                                .clone_from(&self.forum_ui.post_body.text);
                            self.forum_ui.told_body.clone()
                        });
                        self.client.dispatch(Action::WriteNewPost {
                            title: next_title,
                            body: next_body,
                        });
                    }
                }
            }
        }
    }
}

/// Main-area view for a Discord forum channel.
pub fn view(w: &Window, room: &ChatRoom, forum: &ForumView) -> El {
    let look = &w.look;
    let state = w.client.state();
    let info = w.client.app.forum_info(&room.id).unwrap_or_default();
    let posts = w.client.app.forum_posts().unwrap_or_default();
    let can_post = w.client.app.can_post();

    let mut toolbar = row()
        .key("forum/toolbar")
        .w_full()
        .px(16.0)
        .py(10.0)
        .gap(8.0)
        .items_center()
        .child(
            text_input(&w.forum_ui.search, type_::SMALL)
                .key("forum/search")
                .label(tr("Search"))
                .placeholder(tr("Search"), look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .grow(1.0)
                .h(32.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.forum_ui.search)
                .on_submit(|w: &mut Window, _| {
                    let q = w.forum_ui.search.text.trim().to_owned();
                    w.dispatch(Action::SearchPosts(q));
                }),
        );
    let by_creation = forum.by_creation;
    toolbar = toolbar.child(small_button(
        look,
        "forum/sort",
        if by_creation {
            "Creation Time"
        } else {
            "Recent Activity"
        },
        Kind::Plain,
        move |w| w.dispatch(Action::SetForumSort(!by_creation)),
    ));
    if !info.media {
        let gallery = forum.gallery;
        toolbar = toolbar.child(small_button(
            look,
            "forum/layout",
            if gallery { "Gallery" } else { "List" },
            Kind::Plain,
            move |w| w.dispatch(Action::SetForumGallery(!gallery)),
        ));
    }
    if can_post {
        toolbar = toolbar.child(small_button(
            look,
            "forum/new-post",
            tr("New Post"),
            Kind::Primary,
            |w| w.dispatch(Action::NewPost),
        ));
    }

    let mut content = col().w_full().padding(16.0).gap(12.0);
    if !info.tags.is_empty() {
        let active_tags = forum.tags();
        let mut tag_row = row().w_full().gap(6.0).wrap();
        for tag in &info.tags {
            let selected = active_tags.iter().any(|t| t == &tag.id);
            let tag_id = tag.id.clone();
            let label = match &tag.emoji {
                Some(e) if !e.text.is_empty() => format!("{} {}", e.text, tag.name),
                _ => tag.name.clone(),
            };
            tag_row = tag_row.child(small_button(
                look,
                format!("forum/tag/{}", tag.id),
                label,
                if selected { Kind::Primary } else { Kind::Plain },
                move |w| w.dispatch(Action::ToggleForumTag(tag_id.clone())),
            ));
        }
        if !active_tags.is_empty() {
            tag_row = tag_row.child(small_button(
                look,
                "forum/clear-tags",
                tr("Clear"),
                Kind::Plain,
                |w| w.dispatch(Action::ClearForumTags),
            ));
        }
        content = content.child(tag_row);
    }

    if let Some(form) = state.new_post() {
        content = content.child(new_post_form(w, room, form));
    }

    if let Some(found) = &posts.found {
        match found {
            None => {
                content = content.child(text("Searching…").font(type_::ROW).color(look.muted));
            }
            Some(Err(err)) => {
                content = content.child(text(err.clone()).font(type_::ROW).color(look.danger));
            }
            Some(Ok(items)) if items.is_empty() => {
                content = content.child(
                    text("No matching posts.")
                        .font(type_::ROW)
                        .color(look.muted),
                );
            }
            Some(Ok(items)) => {
                for post in items {
                    content = content.child(post_card(look, post));
                }
            }
        }
    } else if posts.active.is_empty() && posts.older.is_empty() {
        content = content.child(
            text("No posts in this forum yet.")
                .font(type_::ROW)
                .color(look.muted),
        );
    } else {
        for post in &posts.active {
            content = content.child(post_card(look, post));
        }
        if !posts.older.is_empty() {
            content = content.child(text("OLDER POSTS").font(type_::HEADING).color(look.muted));
            for post in &posts.older {
                content = content.child(post_card(look, post));
            }
        }
        let total = posts.active.len() + posts.older.len();
        if forum.wants_more(total) && !forum.loading() {
            content = content.child(small_button(
                look,
                "forum/more",
                "Load more",
                Kind::Plain,
                |w| w.dispatch(Action::MorePosts),
            ));
        }
    }

    col()
        .key("forum/view")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(look.chat)
        .child(toolbar)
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

fn new_post_form(w: &Window, room: &ChatRoom, form: &NewPost) -> El {
    let look = &w.look;
    let available_tags = w.client.app.post_tags(&room.id);
    let mut box_el = col()
        .key("forum/post-form")
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .radius(10.0)
        .fill(look.raised)
        .child(text(tr("New Post")).font(type_::TITLE).color(look.text))
        .child(
            text_input(&w.forum_ui.post_title, type_::ROW)
                .key("forum/post-title")
                .label("Title")
                .placeholder("Post title", look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .w_full()
                .h(36.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.forum_ui.post_title),
        )
        .child(
            text_input(&w.forum_ui.post_body, type_::ROW)
                .key("forum/post-body")
                .label("Message")
                .placeholder("Enter a message…", look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .w_full()
                .h(40.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.forum_ui.post_body),
        );

    if !available_tags.is_empty() {
        let mut tags_row = row().w_full().gap(6.0).wrap();
        for tag in &available_tags {
            let chosen = form.tags.iter().any(|t| t == &tag.id);
            let tag_id = tag.id.clone();
            tags_row = tags_row.child(small_button(
                look,
                format!("forum/post-tag/{}", tag.id),
                tag.name.clone(),
                if chosen { Kind::Primary } else { Kind::Plain },
                move |w| w.dispatch(Action::TogglePostTag(tag_id.clone())),
            ));
        }
        box_el = box_el.child(tags_row);
    }

    if let Some(tray) = super::uploads::tray(w) {
        box_el = box_el.child(tray);
    }
    if w.client.state().can_attach() {
        box_el = box_el.child(small_button(
            look,
            "forum/attach",
            tr("Attach files"),
            Kind::Plain,
            |w| w.attach_files(super::uploads::Place::Channel),
        ));
    }

    if let Some(error) = &form.error {
        box_el = box_el.child(text(error.clone()).font(type_::SMALL).color(look.danger));
    }

    if form.leaving {
        box_el = box_el.child(
            row()
                .key("forum/post-leaving")
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    text("Discard this post?")
                        .font(type_::SMALL)
                        .color(look.text)
                        .grow(1.0),
                )
                .child(small_button(
                    look,
                    "forum/post-stay",
                    tr("Keep Editing"),
                    Kind::Plain,
                    |w| w.dispatch(Action::StayInNewPost),
                ))
                .child(
                    small_button(
                        look,
                        "forum/post-discard",
                        tr("Discard"),
                        Kind::Plain,
                        |w| w.dispatch(Action::LeaveNewPost),
                    )
                    .fill(look.danger),
                ),
        );
    }

    box_el.child(
        row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .child(button(
                look,
                "forum/post-cancel",
                tr("Cancel"),
                Kind::Plain,
                Some(|w| w.dispatch(Action::CloseNewPost)),
            ))
            .child(button(
                look,
                "forum/post-submit",
                tr("Post"),
                Kind::Primary,
                (!form.posting).then_some(|w: &mut Window| {
                    w.sync_forum();
                    w.dispatch(Action::CreatePost);
                }),
            )),
    )
}

fn post_card(look: &Look, post: &ForumPost) -> El {
    let room_id = post.thread.room.clone();
    let mut head = row().w_full().gap(6.0).items_center();
    if post.thread.pinned {
        head = head.child(text("📌").font(type_::SMALL).color(look.accent));
    }
    if post.new {
        head = head.child(text("NEW").font(type_::SMALL).color(look.accent));
    }
    head = head
        .child(
            text(post.thread.name.clone())
                .font(type_::NAME)
                .color(look.text)
                .grow(1.0)
                .truncate(),
        )
        .child(
            text(format!("💬 {}", post.thread.replies))
                .font(type_::SMALL)
                .color(look.muted),
        );

    let mut card = col()
        .key(format!("forum/post/{}", post.thread.room))
        .role("button")
        .label(&post.thread.name)
        .focusable(true)
        .w_full()
        .padding(12.0)
        .gap(6.0)
        .radius(10.0)
        .fill(look.raised)
        .hover(look.hover)
        .on_press(move |w: &mut Window| w.dispatch(Action::OpenAside(room_id.clone())))
        .child(head);

    if let Some(Some(starter)) = &post.starter
        && !starter.text.is_empty()
    {
        card = card.child(
            text(format!("{}: {}", starter.author.name, starter.text))
                .font(type_::SMALL)
                .color(look.secondary)
                .truncate(),
        );
    }

    if !post.tags.is_empty() {
        let mut chips = row().gap(6.0).wrap();
        for tag in &post.tags {
            chips = chips.child(
                row().px(6.0).py(2.0).radius(4.0).fill(look.field).child(
                    text(tag.name.clone())
                        .font(type_::SMALL)
                        .color(look.secondary),
                ),
            );
        }
        card = card.child(chips);
    }

    card
}
