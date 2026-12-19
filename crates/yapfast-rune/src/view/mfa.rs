//! Two-factor authentication (MFA) verification modal and global status banners
//! (Discord disconnected, dismissible notices, voice errors).

use rune::{Align, El, TextEdit, col, el, row, text, text_input};
use yapfast_core::{
    application::{Action, MfaPrompt},
    chat::MfaMethod,
    i18n::tr,
};

use super::kit::{Kind, button, line, small_button};
use crate::{
    look::{rgb, type_},
    window::Window,
};

/// Window-local code input for the active MFA prompt.
pub struct MfaUi {
    pub code: TextEdit,
    told_code: String,
    prompt_id: Option<u64>,
    method: Option<MfaMethod>,
}

impl Default for MfaUi {
    fn default() -> Self {
        Self {
            code: TextEdit::new(""),
            told_code: String::new(),
            prompt_id: None,
            method: None,
        }
    }
}

impl Window {
    pub(crate) fn sync_mfa(&mut self) {
        let active = self
            .client
            .state()
            .mfa
            .first()
            .map(|p| (p.id, p.method, p.code.clone()));
        match active {
            None => {
                if self.mfa_ui.prompt_id.is_some() {
                    self.mfa_ui.prompt_id = None;
                    self.mfa_ui.method = None;
                    self.mfa_ui.code = TextEdit::new("");
                    self.mfa_ui.told_code.clear();
                }
            }
            Some((id, method, code)) => {
                if self.mfa_ui.prompt_id != Some(id) || self.mfa_ui.method != method {
                    self.mfa_ui.prompt_id = Some(id);
                    self.mfa_ui.method = method;
                    let edit = if method == Some(MfaMethod::Password) {
                        TextEdit::new(&code).secure()
                    } else {
                        TextEdit::new(&code)
                    };
                    self.mfa_ui.code = edit;
                    self.mfa_ui.told_code = code;
                } else if self.mfa_ui.code.text != self.mfa_ui.told_code {
                    let next = self.mfa_ui.code.text.clone();
                    self.mfa_ui.told_code.clone_from(&next);
                    self.client.dispatch(Action::WriteMfa(next));
                } else if code != self.mfa_ui.told_code {
                    self.mfa_ui.code.replace_text(code.clone());
                    self.mfa_ui.told_code = code;
                }
            }
        }
    }
}

/// Global status banners rendered at the top of the conversation area when
/// Discord stopped reconnecting, a notice is active, or a voice error occurred.
pub fn global_banners(w: &Window) -> Option<El> {
    let look = &w.look;
    let state = w.client.state();
    let has_any =
        state.discord_stopped.is_some() || state.notice.is_some() || state.voice.error.is_some();
    if !has_any {
        return None;
    }
    let mut stack = col().w_full();
    if let Some(stopped) = &state.discord_stopped {
        let mut bar = row()
            .key("banner/discord-stopped")
            .w_full()
            .px(14.0)
            .py(8.0)
            .items_center()
            .gap(10.0)
            .fill(look.danger.alpha(0.2))
            .child(
                text(stopped.reason.clone())
                    .font(type_::SMALL)
                    .color(look.text)
                    .grow(1.0)
                    .wrap(),
            );
        if stopped.relink {
            bar = bar.child(small_button(
                look,
                "banner/relink",
                "Link Discord",
                Kind::Primary,
                |w| w.dispatch(Action::LinkDiscord),
            ));
        }
        stack = stack.child(bar).child(line(look));
    }
    if let Some(notice) = &state.notice {
        stack = stack
            .child(
                row()
                    .key("banner/notice")
                    .w_full()
                    .px(14.0)
                    .py(8.0)
                    .items_center()
                    .gap(10.0)
                    .fill(look.accent.alpha(0.18))
                    .child(
                        text(notice.clone())
                            .font(type_::SMALL)
                            .color(look.text)
                            .grow(1.0)
                            .wrap(),
                    )
                    .child(small_button(
                        look,
                        "banner/notice-dismiss",
                        tr("Dismiss"),
                        Kind::Plain,
                        |w| {
                            w.dispatch(Action::DismissNotice);
                        },
                    )),
            )
            .child(line(look));
    }
    if let Some(err) = &state.voice.error {
        stack = stack
            .child(
                row()
                    .key("banner/voice-error")
                    .w_full()
                    .px(14.0)
                    .py(8.0)
                    .items_center()
                    .gap(10.0)
                    .fill(look.danger.alpha(0.2))
                    .child(
                        text(err.clone())
                            .font(type_::SMALL)
                            .color(look.text)
                            .grow(1.0)
                            .wrap(),
                    )
                    .child(small_button(
                        look,
                        "banner/voice-dismiss",
                        "×",
                        Kind::Plain,
                        |w| {
                            w.dispatch(Action::DismissVoiceError);
                        },
                    )),
            )
            .child(line(look));
    }
    Some(stack)
}

/// Modal prompt for Discord two-factor verification (`AppState::mfa`).
pub fn modal(w: &Window, prompt: &MfaPrompt) -> El {
    let look = &w.look;
    let mut card = col()
        .key("mfa/modal")
        .w(420.0)
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(look.sidebar)
        .child(
            text("Verify your identity")
                .font(type_::TITLE)
                .color(look.text),
        );

    match prompt.method {
        None => {
            card = card.child(
                text("Choose a verification method:")
                    .font(type_::ROW)
                    .color(look.secondary),
            );
            for method in prompt.usable() {
                card = card.child(
                    row()
                        .key(format!("mfa/method/{}", method_key(method)))
                        .role("button")
                        .label(method_label(method))
                        .focusable(true)
                        .w_full()
                        .padding(10.0)
                        .radius(6.0)
                        .fill(look.chat)
                        .hover(look.hover)
                        .child(text(method_label(method)).font(type_::ROW).color(look.text))
                        .on_press(move |w: &mut Window| {
                            w.dispatch(Action::ChooseMfa(Some(method)));
                        }),
                );
            }
        }
        Some(method) if prompt.warning() => {
            card = card
                .child(
                    text("Backup codes can only be used once. Continue with a backup code?")
                        .font(type_::ROW)
                        .color(look.secondary)
                        .wrap(),
                )
                .child(
                    row()
                        .w_full()
                        .justify_end()
                        .gap(8.0)
                        .child(button(
                            look,
                            "mfa/other",
                            tr("Back"),
                            Kind::Plain,
                            Some(|w| w.dispatch(Action::ChooseMfa(None))),
                        ))
                        .child(button(
                            look,
                            "mfa/confirm-warning",
                            tr("Confirm"),
                            Kind::Primary,
                            Some(|w| w.dispatch(Action::ConfirmMfa)),
                        )),
                );
            let _ = method;
        }
        Some(method) => {
            let subtitle = match method {
                MfaMethod::App => "Enter the 6-digit code from your authenticator app.".to_owned(),
                MfaMethod::Sms => match &prompt.phone {
                    Some(phone) => format!("Enter the 6-digit code texted to {phone}."),
                    None => "Enter the 6-digit SMS code sent to your phone.".to_owned(),
                },
                MfaMethod::Password => "Enter your Discord account password.".to_owned(),
                MfaMethod::Backup => {
                    "Enter one of your 8-character Discord backup codes.".to_owned()
                }
                MfaMethod::Passkey => "Passkeys require the official Discord app.".to_owned(),
            };
            let placeholder = match method {
                MfaMethod::App | MfaMethod::Sms => "000000",
                MfaMethod::Backup => "xxxx-xxxx",
                MfaMethod::Password => "Password",
                MfaMethod::Passkey => "",
            };
            card = card
                .child(text(subtitle).font(type_::ROW).color(look.secondary).wrap())
                .child(
                    text_input(&w.mfa_ui.code, type_::ROW)
                        .key("mfa/code")
                        .label(method_label(method))
                        .placeholder(placeholder, look.faint)
                        .align_y(Align::Center)
                        .color(look.text)
                        .w_full()
                        .h(36.0)
                        .px(10.0)
                        .radius(6.0)
                        .fill(look.field)
                        .on_edit(|w: &mut Window| &mut w.mfa_ui.code)
                        .on_submit(|w: &mut Window, _| w.dispatch(Action::ConfirmMfa)),
                );
            if method == MfaMethod::Sms {
                card = card.child(small_button(
                    look,
                    "mfa/resend",
                    "Resend SMS code",
                    Kind::Plain,
                    |w| w.dispatch(Action::ResendMfa),
                ));
            }
            if let Some(err) = &prompt.error {
                card = card.child(text(err.clone()).font(type_::SMALL).color(look.danger));
            }
            let mut footer = row().w_full().items_center().gap(8.0);
            if prompt.usable().count() > 1 {
                footer = footer.child(small_button(
                    look,
                    "mfa/choose-other",
                    "Other method",
                    Kind::Plain,
                    |w| w.dispatch(Action::ChooseMfa(None)),
                ));
            }
            footer = footer
                .child(el().grow(1.0))
                .child(button(
                    look,
                    "mfa/cancel",
                    tr("Cancel"),
                    Kind::Plain,
                    Some(|w| w.dispatch(Action::CancelMfa)),
                ))
                .child(button(
                    look,
                    "mfa/confirm",
                    tr("Confirm"),
                    Kind::Primary,
                    prompt
                        .ready()
                        .then_some(|w: &mut Window| w.dispatch(Action::ConfirmMfa)),
                ));
            card = card.child(line(look)).child(footer);
        }
    }

    if prompt.method.is_none() {
        card = card.child(row().w_full().justify_end().child(button(
            look,
            "mfa/cancel",
            tr("Cancel"),
            Kind::Plain,
            Some(|w| w.dispatch(Action::CancelMfa)),
        )));
    }

    el().w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .child(
            el().key("mfa/backdrop")
                .w_full()
                .h_full()
                .absolute(0.0, 0.0)
                .fill(rgb(0x000000).alpha(0.55))
                .on_press(|w: &mut Window| w.dispatch(Action::CancelMfa)),
        )
        .child(el().w_full().h_full().center().child(card))
}

fn method_label(method: MfaMethod) -> &'static str {
    match method {
        MfaMethod::App => "Authenticator App",
        MfaMethod::Sms => "SMS Code",
        MfaMethod::Password => "Password",
        MfaMethod::Backup => "Backup Code",
        MfaMethod::Passkey => "Passkey",
    }
}

fn method_key(method: MfaMethod) -> &'static str {
    match method {
        MfaMethod::App => "app",
        MfaMethod::Sms => "sms",
        MfaMethod::Password => "password",
        MfaMethod::Backup => "backup",
        MfaMethod::Passkey => "passkey",
    }
}
