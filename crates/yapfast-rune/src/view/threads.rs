//! Discord threads: message thread link cards, the channel's thread list panel,
//! the beside thread timeline/composer (`Aside`), and the "New Thread" form.

use rune::{Align, El, TextEdit, col, row, text, text_input};
use yapfast_core::{
    application::{Action, NewThread},
    chat::ThreadLink,
    i18n::tr,
};

use super::kit::{Kind, button, line, small_button};
use crate::{look::type_, window::Window};

const PANEL_WIDTH: f32 = 340.0;

/// UI state for the beside thread composer, thread search, and new-thread form.
pub struct ThreadsUi {
    pub aside_composer: TextEdit,
    aside_room: Option<String>,
    told_aside_draft: String,
    pub search: TextEdit,
    pub new_name: TextEdit,
    pub new_body: TextEdit,
    new_room: Option<String>,
    told_new_name: String,
    told_new_body: String,
}

impl Default for ThreadsUi {
    fn default() -> Self {
        Self {
            aside_composer: TextEdit::new(""),
            aside_room: None,
            told_aside_draft: String::new(),
            search: TextEdit::new(""),
            new_name: TextEdit::new(""),
            new_body: TextEdit::new(""),
            new_room: None,
            told_new_name: String::new(),
            told_new_body: String::new(),
        }
    }
}

impl Window {
    pub(crate) fn sync_threads(&mut self) {
        let state = self.client.state();
        let aside_room = state.aside.as_ref().map(|a| a.room.clone());
        if aside_room != self.threads_ui.aside_room {
            self.threads_ui.aside_room = aside_room;
            let draft = state.aside_draft().to_owned();
            self.threads_ui.aside_composer = TextEdit::new(draft.clone());
            self.threads_ui.told_aside_draft = draft;
        } else if self.threads_ui.aside_room.is_some() {
            if self.threads_ui.aside_composer.text != self.threads_ui.told_aside_draft {
                self.threads_ui
                    .told_aside_draft
                    .clone_from(&self.threads_ui.aside_composer.text);
                let text = self.threads_ui.told_aside_draft.clone();
                self.client.dispatch(Action::SetAsideDraft(text));
            } else {
                let draft = self.client.state().aside_draft();
                if draft != self.threads_ui.told_aside_draft {
                    self.threads_ui
                        .aside_composer
                        .replace_text(draft.to_owned());
                    self.threads_ui
                        .told_aside_draft
                        .clone_from(&self.threads_ui.aside_composer.text);
                }
            }
        }

        let new_form = self
            .client
            .state()
            .new_thread()
            .map(|f| (f.room.clone(), f.name.clone(), f.body.clone()));
        match new_form {
            None => {
                if self.threads_ui.new_room.take().is_some() {
                    self.threads_ui.new_name = TextEdit::new("");
                    self.threads_ui.new_body = TextEdit::new("");
                    self.threads_ui.told_new_name.clear();
                    self.threads_ui.told_new_body.clear();
                }
            }
            Some((room, name, body)) => {
                if self.threads_ui.new_room.as_deref() != Some(room.as_str()) {
                    self.threads_ui.new_room = Some(room);
                    self.threads_ui.new_name = TextEdit::new(name.clone());
                    self.threads_ui.new_body = TextEdit::new(body.clone());
                    self.threads_ui.told_new_name = name;
                    self.threads_ui.told_new_body = body;
                } else {
                    let name_changed =
                        self.threads_ui.new_name.text != self.threads_ui.told_new_name;
                    let body_changed =
                        self.threads_ui.new_body.text != self.threads_ui.told_new_body;
                    if name_changed || body_changed {
                        let next_name = name_changed.then(|| {
                            self.threads_ui
                                .told_new_name
                                .clone_from(&self.threads_ui.new_name.text);
                            self.threads_ui.told_new_name.clone()
                        });
                        let next_body = body_changed.then(|| {
                            self.threads_ui
                                .told_new_body
                                .clone_from(&self.threads_ui.new_body.text);
                            self.threads_ui.told_new_body.clone()
                        });
                        self.client.dispatch(Action::WriteNewThread {
                            name: next_name,
                            body: next_body,
                        });
                    }
                }
            }
        }
    }

    pub fn send_aside(&mut self) {
        self.sync_threads();
        self.dispatch(Action::SendAside);
        let draft = self.client.state().aside_draft().to_owned();
        self.threads_ui.aside_composer.replace_text(draft.clone());
        self.threads_ui.told_aside_draft = draft;
    }
}

/// Compact thread card rendered under a message that started a thread.
pub fn message_link(w: &Window, thread: &ThreadLink) -> El {
    let look = &w.look;
    let room_id = thread.room.clone();
    let count_label = match thread.messages {
        Some(1) => "1 message".to_owned(),
        Some(n) => format!("{n} messages"),
        None => "View thread".to_owned(),
    };
    let mut card = col()
        .key(format!("thread/link/{}", thread.room))
        .role("button")
        .label(&thread.name)
        .focusable(true)
        .mt(4.0)
        .px(10.0)
        .py(8.0)
        .gap(4.0)
        .radius(8.0)
        .fill(look.raised)
        .hover(look.hover)
        .on_press(move |w: &mut Window| w.dispatch(Action::OpenAside(room_id.clone())))
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(text("🧵").font(type_::SMALL).color(look.accent))
                .child(
                    text(thread.name.clone())
                        .font(type_::NAME)
                        .color(look.text)
                        .truncate(),
                )
                .child(text(count_label).font(type_::SMALL).color(look.accent)),
        );
    if let Some(recent) = &thread.recent {
        card = card.child(
            text(format!("{}: {}", recent.author.name, recent.text))
                .font(type_::SMALL)
                .color(look.secondary)
                .truncate(),
        );
    }
    card
}

/// Side panel form for starting a new thread (`AppState::new_thread`).
pub fn new_thread_panel(w: &Window, form: &NewThread) -> El {
    let look = &w.look;
    let header = row()
        .w_full()
        .h(48.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .child(
            text(tr("New Thread"))
                .font(type_::TITLE)
                .color(look.text)
                .grow(1.0)
                .truncate(),
        )
        .child(small_button(
            look,
            "new-thread/close",
            "×",
            Kind::Plain,
            |w| w.dispatch(Action::CloseNewThread),
        ));

    let name_placeholder = if form.default_name.is_empty() {
        "Thread Name"
    } else {
        form.default_name.as_str()
    };

    let mut content = col()
        .w_full()
        .grow(1.0)
        .padding(12.0)
        .gap(10.0)
        .child(text("Thread Name").font(type_::HEADING).color(look.muted))
        .child(
            text_input(&w.threads_ui.new_name, type_::ROW)
                .key("new-thread/name")
                .label("Thread Name")
                .placeholder(name_placeholder, look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .w_full()
                .h(36.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.threads_ui.new_name),
        );

    if form.can_private && !form.only_private {
        let is_private = form.private;
        content = content.child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    text(tr("Private Thread"))
                        .font(type_::ROW)
                        .color(look.text)
                        .grow(1.0),
                )
                .child(small_button(
                    look,
                    "new-thread/private",
                    if is_private { "On" } else { "Off" },
                    if is_private {
                        Kind::Primary
                    } else {
                        Kind::Plain
                    },
                    move |w| w.dispatch(Action::SetThreadPrivate(!is_private)),
                )),
        );
    }

    content = content
        .child(text("Message").font(type_::HEADING).color(look.muted))
        .child(
            text_input(&w.threads_ui.new_body, type_::ROW)
                .key("new-thread/body")
                .label("Message")
                .placeholder("Write a message to start the thread", look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .w_full()
                .h(40.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.threads_ui.new_body)
                .on_submit(|w: &mut Window, _| {
                    w.sync_threads();
                    w.dispatch(Action::CreateThread);
                }),
        );

    if let Some(tray) = super::uploads::first_tray(w) {
        content = content.child(tray);
    }
    if w.client.state().can_attach_first() {
        content = content.child(small_button(
            look,
            "new-thread/attach",
            tr("Attach files"),
            Kind::Plain,
            |w| w.attach_files(super::uploads::Place::First),
        ));
    }

    if let Some(error) = &form.error {
        content = content.child(text(error.clone()).font(type_::SMALL).color(look.danger));
    }

    if form.leaving {
        content = content.child(
            col()
                .key("new-thread/leaving")
                .w_full()
                .padding(10.0)
                .gap(8.0)
                .radius(8.0)
                .fill(look.raised)
                .child(
                    text("Discard this new thread?")
                        .font(type_::ROW)
                        .color(look.text),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(button(
                            look,
                            "new-thread/stay",
                            tr("Keep Editing"),
                            Kind::Plain,
                            Some(|w| w.dispatch(Action::StayInNewThread)),
                        ))
                        .child(
                            button(
                                look,
                                "new-thread/discard",
                                tr("Discard"),
                                Kind::Plain,
                                Some(|w| w.dispatch(Action::LeaveNewThread)),
                            )
                            .fill(look.danger),
                        ),
                ),
        );
    }

    let footer = row()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .justify_end()
        .child(button(
            look,
            "new-thread/cancel",
            tr("Cancel"),
            Kind::Plain,
            Some(|w| w.dispatch(Action::CloseNewThread)),
        ))
        .child(button(
            look,
            "new-thread/submit",
            tr("Create Thread"),
            Kind::Primary,
            (!form.starting).then_some(|w: &mut Window| {
                w.sync_threads();
                w.dispatch(Action::CreateThread);
            }),
        ));

    col()
        .key("new-thread/panel")
        .w(PANEL_WIDTH)
        .h_full()
        .min_h(0.0)
        .fill(look.sidebar)
        .on_drop_hover(|w: &mut Window, over, _| {
            w.set_drop_hover(super::uploads::Place::First, over);
        })
        .on_drop_files(|w: &mut Window, paths, _| {
            w.stage_dropped(super::uploads::Place::First, paths);
        })
        .child(header)
        .child(line(look))
        .child(content)
        .child(line(look))
        .child(footer)
}
