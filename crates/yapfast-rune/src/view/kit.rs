//! The small pieces the views share: buttons, a line, an avatar's
//! initials, a count pill. yapfast-iced-kit's equivalents, as far as the
//! ported views need them; the rest come as the views that use them do.

use rune::{El, el, row, text};

use crate::{
    look::{Look, type_},
    window::Window,
};

/// How a button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Plain,
}

/// A labelled button; `press` is none while it's unavailable.
pub fn button(
    look: &Look,
    key: &str,
    label: &str,
    kind: Kind,
    press: Option<fn(&mut Window)>,
) -> El {
    let (ground, ink) = match kind {
        Kind::Primary => (look.accent, look.on_accent),
        Kind::Plain => (look.raised, look.text),
    };
    let enabled = press.is_some();
    let mut button = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(enabled)
        .h(36.0)
        .px(16.0)
        .center()
        .radius(8.0)
        .fill(if enabled { ground } else { ground.alpha(0.5) })
        .child(text(label).font(type_::ROW).color(ink));
    if let Some(press) = press {
        button = button.hover(ground.mix(look.text, 0.08)).on_press(press);
    }
    button
}

/// A one-point line across, in the theme's line colour.
pub fn line(look: &Look) -> El {
    el().w_full().h(1.0).fill(look.line)
}

/// A round picture's stand-in: the name's first letter on the avatar
/// ground, until pictures are ported.
pub fn initials(look: &Look, name: &str, side: f32) -> El {
    let letter: String = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .into_iter()
        .collect();
    el().size(side, side)
        .radius(side / 2.0)
        .fill(look.avatar)
        .center()
        .child(
            text(letter.to_uppercase())
                .font(type_::NAME)
                .color(look.text),
        )
}

/// The red pill with a count of mentions.
pub fn count_pill(look: &Look, count: u64) -> El {
    let shown = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    el().h(16.0)
        .min_w(16.0)
        .px(4.0)
        .radius(8.0)
        .fill(look.danger)
        .center()
        .child(text(shown).font(type_::SMALL).color(look.on_danger))
}
