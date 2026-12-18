//! Discord server onboarding questions and membership verification (rules
//! screening) screen (`AppState::onboarding`).

use rune::{El, ScrollSpec, col, el, row, text};
use yapfast_core::{
    application::{Action, OnboardingScreen},
    chat::{VerificationAnswer, VerificationKind},
    i18n::tr,
};

use super::kit::{Kind, button, line, small_button};
use crate::{look::type_, window::Window};

/// Main-area Onboarding & Rules Screening flow.
pub fn view(w: &Window, screen: &OnboardingScreen) -> El {
    let look = &w.look;
    let total = screen.total_steps().max(1);
    let step_num = (screen.step + 1).min(total);

    let header = row()
        .key("onboarding/header")
        .w_full()
        .h(48.0)
        .px(16.0)
        .gap(8.0)
        .items_center()
        .child(
            text(format!(
                "{} — Step {step_num} of {total}",
                screen.server_name
            ))
            .font(type_::TITLE)
            .color(look.text)
            .grow(1.0)
            .truncate(),
        )
        .child(small_button(
            look,
            "onboarding/dismiss",
            tr("Close"),
            Kind::Plain,
            |w| w.dispatch(Action::DismissOnboarding),
        ));

    let mut body = col().w_full().padding(20.0).gap(12.0);
    if screen.loading {
        body = body.child(
            text("Loading onboarding…")
                .font(type_::ROW)
                .color(look.muted),
        );
    } else if let Some(prompt) = screen.current_prompt() {
        let mut head = row().gap(8.0).items_center().child(
            text(prompt.title.clone())
                .font(type_::TITLE)
                .color(look.text),
        );
        if prompt.required {
            head = head.child(text("Required").font(type_::SMALL).color(look.danger));
        }
        body = body.child(head);
        let picked = screen.selected_for(&prompt.id);
        for opt in &prompt.options {
            let chosen = picked.iter().any(|id| id == &opt.id);
            let prompt_id = prompt.id.clone();
            let opt_id = opt.id.clone();
            let mut card = col()
                .key(format!("onboarding/opt/{}/{}", prompt.id, opt.id))
                .role("button")
                .label(&opt.title)
                .focusable(true)
                .w_full()
                .padding(12.0)
                .gap(4.0)
                .radius(8.0)
                .fill(if chosen {
                    look.accent.alpha(0.2)
                } else {
                    look.raised
                })
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::ToggleOnboardingOption {
                        prompt: prompt_id.clone(),
                        option: opt_id.clone(),
                    });
                })
                .child(text(opt.title.clone()).font(type_::NAME).color(look.text));
            if !opt.description.is_empty() {
                card = card.child(
                    text(opt.description.clone())
                        .font(type_::SMALL)
                        .color(look.secondary)
                        .wrap(),
                );
            }
            body = body.child(card);
        }
    } else if screen.on_verification()
        && let Some(form) = &screen.verification
    {
        if let Some(desc) = &form.description {
            body = body.child(
                text(desc.clone())
                    .font(type_::ROW)
                    .color(look.secondary)
                    .wrap(),
            );
        }
        for (idx, field) in form.fields.iter().enumerate() {
            match &field.kind {
                VerificationKind::Terms => {
                    let agreed = matches!(field.answer, Some(VerificationAnswer::Terms(true)));
                    let mut rules = col()
                        .w_full()
                        .padding(12.0)
                        .gap(6.0)
                        .radius(8.0)
                        .fill(look.raised)
                        .child(text(field.label.clone()).font(type_::NAME).color(look.text));
                    for rule in &field.values {
                        rules = rules.child(
                            text(format!("• {rule}"))
                                .font(type_::SMALL)
                                .color(look.secondary)
                                .wrap(),
                        );
                    }
                    rules = rules.child(small_button(
                        look,
                        format!("onboarding/terms/{idx}"),
                        if agreed {
                            "Agreed to rules"
                        } else {
                            "I have read and agree to the rules"
                        },
                        if agreed { Kind::Primary } else { Kind::Plain },
                        move |w| {
                            w.dispatch(Action::SetVerificationTerms {
                                index: idx,
                                agreed: !agreed,
                            });
                        },
                    ));
                    body = body.child(rules);
                }
                VerificationKind::MultipleChoice => {
                    let chosen = match field.answer {
                        Some(VerificationAnswer::Choice(c)) => Some(c),
                        _ => None,
                    };
                    let mut choices = col()
                        .w_full()
                        .padding(12.0)
                        .gap(6.0)
                        .radius(8.0)
                        .fill(look.raised)
                        .child(text(field.label.clone()).font(type_::NAME).color(look.text));
                    for (c_idx, choice_label) in field.choices.iter().enumerate() {
                        choices = choices.child(small_button(
                            look,
                            format!("onboarding/choice/{idx}/{c_idx}"),
                            choice_label.clone(),
                            if chosen == Some(c_idx) {
                                Kind::Primary
                            } else {
                                Kind::Plain
                            },
                            move |w| {
                                w.dispatch(Action::SetVerificationChoice {
                                    index: idx,
                                    choice: c_idx,
                                });
                            },
                        ));
                    }
                    body = body.child(choices);
                }
                VerificationKind::TextInput
                | VerificationKind::Paragraph
                | VerificationKind::Other(_) => {
                    body = body.child(
                        col()
                            .w_full()
                            .padding(12.0)
                            .gap(4.0)
                            .radius(8.0)
                            .fill(look.raised)
                            .child(text(field.label.clone()).font(type_::NAME).color(look.text)),
                    );
                }
            }
        }
    }

    if let Some(err) = &screen.error {
        body = body.child(text(err.clone()).font(type_::SMALL).color(look.danger));
    }

    let mut footer = row().w_full().padding(16.0).gap(8.0).items_center();
    if screen.step > 0 {
        footer = footer.child(button(
            look,
            "onboarding/back",
            tr("Back"),
            Kind::Plain,
            Some(|w| w.dispatch(Action::OnboardingBack)),
        ));
    }
    footer = footer.child(el().grow(1.0));
    let can_advance = screen.can_advance();
    if screen.is_last_step() {
        footer = footer.child(button(
            look,
            "onboarding/finish",
            tr("Finish"),
            Kind::Primary,
            can_advance.then_some(|w: &mut Window| w.dispatch(Action::SubmitOnboarding)),
        ));
    } else {
        footer = footer.child(button(
            look,
            "onboarding/next",
            tr("Next"),
            Kind::Primary,
            can_advance.then_some(|w: &mut Window| w.dispatch(Action::OnboardingNext)),
        ));
    }

    col()
        .key("onboarding/screen")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(look.chat)
        .child(header)
        .child(line(look))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(body),
        )
        .child(line(look))
        .child(footer)
}
