//! Interactive Discord poll cards rendered inside timeline messages.

use rune::{El, col, el, row, text};
use yapfast_core::{
    application::Action,
    chat::{ChatMessage, Poll},
    i18n::tr,
};

use super::kit::{Kind, small_button};
use crate::{look::type_, window::Window};

pub fn view(w: &Window, message: &ChatMessage, poll: &Poll) -> El {
    let look = &w.look;
    let state = w.client.state();
    let total: usize = poll.answers.iter().map(|a| a.votes).sum();
    let voted = poll.answers.iter().any(|a| a.mine);
    let show_results = poll.finalized || voted;
    let item = &message.item;

    let mut card = col()
        .key(format!("poll/{item}"))
        .max_w(420.0)
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(8.0)
        .fill(look.raised)
        .child(
            text(&poll.question)
                .font(type_::TITLE)
                .color(look.text)
                .wrap(),
        )
        .child(
            text(if poll.finalized {
                tr("Poll closed")
            } else if poll.multiselect {
                tr("Select one or more answers")
            } else {
                tr("Select one answer")
            })
            .font(type_::SMALL)
            .color(look.muted),
        );

    for answer in &poll.answers {
        let mut label = String::new();
        if let Some(emoji) = &answer.emoji {
            label.push_str(emoji);
            label.push(' ');
        }
        label.push_str(&answer.text);
        let pct = (answer.votes * 100).checked_div(total).unwrap_or(0);
        let mut line = row().w_full().items_center().gap(8.0).child(
            text(if answer.mine {
                format!("✓ {label}")
            } else {
                label
            })
            .font(type_::ROW)
            .color(look.text)
            .grow(1.0)
            .wrap(),
        );
        if show_results {
            line = line.child(
                text(format!("{} ({pct}%)", answer.votes))
                    .font(type_::SMALL)
                    .color(look.secondary),
            );
        }
        let mut option = col()
            .key(format!("poll-answer/{item}/{}", answer.id))
            .w_full()
            .px(10.0)
            .py(8.0)
            .gap(4.0)
            .radius(6.0)
            .fill(if answer.mine {
                look.accent.alpha(0.25)
            } else {
                look.chat
            })
            .child(line);
        if show_results && total > 0 {
            let fraction = (answer.votes as f32 / total as f32).clamp(0.0, 1.0);
            option = option.child(
                el().w_full().h(4.0).radius(2.0).fill(look.sidebar).child(
                    el().w((380.0 * fraction).max(2.0))
                        .h(4.0)
                        .radius(2.0)
                        .fill(if answer.mine { look.accent } else { look.muted }),
                ),
            );
        }
        if !poll.finalized {
            let mut next: Vec<u64> = poll
                .answers
                .iter()
                .filter(|a| a.mine)
                .map(|a| a.id)
                .collect();
            if poll.multiselect {
                if let Some(pos) = next.iter().position(|&id| id == answer.id) {
                    next.remove(pos);
                } else {
                    next.push(answer.id);
                }
            } else if answer.mine {
                next.clear();
            } else {
                next = vec![answer.id];
            }
            let target = item.clone();
            option = option
                .role("button")
                .label(&answer.text)
                .focusable(true)
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::Vote {
                        item: target.clone(),
                        answers: next.clone(),
                    });
                });
        }
        card = card.child(option);
    }

    if state.confirm_end_poll.as_deref() == Some(item.as_str()) {
        card = card.child(
            row()
                .gap(6.0)
                .items_center()
                .child(small_button(
                    look,
                    "poll/end-cancel",
                    tr("Cancel"),
                    Kind::Plain,
                    |w| w.dispatch(Action::CancelEndPoll),
                ))
                .child(
                    small_button(
                        look,
                        "poll/end-confirm",
                        tr("End Poll Now"),
                        Kind::Plain,
                        |w| w.dispatch(Action::EndPoll),
                    )
                    .fill(look.danger),
                ),
        );
    } else if !poll.finalized {
        let mut footer = row().w_full().gap(6.0).items_center();
        if voted {
            let target = item.clone();
            footer = footer.child(small_button(
                look,
                format!("poll/remove-vote/{item}"),
                tr("Remove Vote"),
                Kind::Plain,
                move |w| {
                    w.dispatch(Action::Vote {
                        item: target.clone(),
                        answers: vec![],
                    });
                },
            ));
        }
        if poll.can_end {
            let target = item.clone();
            footer = footer.child(small_button(
                look,
                format!("poll/end/{item}"),
                tr("End Poll Now"),
                Kind::Plain,
                move |w| w.dispatch(Action::AskEndPoll(target.clone())),
            ));
        }
        if voted || poll.can_end {
            card = card.child(footer);
        }
    }
    card
}
