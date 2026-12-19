//! A tile popped out of the stage, as a card of its own over the window:
//! the stream or camera (or the person's picture) with its title, back to
//! the stage with Return to Yapfast. Rune draws one window, so the card is
//! in it; the stage and the corner leave out what is popped.

use rune::{El, Pixels, SurfaceFit, col, el, row, text};
use yapfast_core::{
    application::Action,
    i18n::{self, tr},
    voice::{Command, SharePhase},
};

use super::{
    share_status,
    stage::{self, Focus},
    tile_view::{glass, pill, watch_status},
};
use crate::{
    look::{rgb, type_},
    window::Window,
};

/// A card's picture, and the room it leaves for the title above it.
pub const PICTURE: (f32, f32) = (320.0, 180.0);
const TITLE: f32 = 32.0;
const OFFSET: f32 = 28.0;

/// What a tile shows, wherever it is drawn: the corner, or a card.
pub struct Source<'a> {
    pub pixels: Option<&'a Pixels>,
    pub title: String,
    /// What the stream or camera is doing while it has no picture.
    pub status: String,
    pub live: bool,
    pub viewers: Option<String>,
    /// What stops it: the button's words, and the command.
    pub stop: Option<(&'static str, Command)>,
    /// A stream not watched, by its streamer's id.
    pub watch: Option<String>,
}

/// What a tile pops out as, in the menu's words: a stream, a camera
/// (Video) or someone's picture (User).
pub fn label(w: &Window, tile: &Focus) -> &'static str {
    match tile {
        Focus::OwnScreen | Focus::Stream(_) => tr("Pop Out Stream"),
        Focus::Person(id) => {
            let filming = w.client.state().voice.participants.iter().any(|person| {
                &person.id == id && stage::camera_shown(person, Some(&w.areas.calls.disabled_video))
            });
            if filming {
                tr("Pop Out Video")
            } else {
                tr("Pop Out User")
            }
        }
    }
}

/// Pops `tile` out of the stage; what was large there is no longer.
pub fn pop(w: &mut Window, tile: Focus) {
    let calls = &mut w.areas.calls;
    if calls.popped.contains(&tile) {
        return;
    }
    if calls.focus.as_ref() == Some(&tile) {
        calls.focus = None;
        calls.full = false;
    }
    calls.popped.push(tile);
}

/// Returns `tile` to the stage.
pub fn bring_back(w: &mut Window, tile: &Focus) {
    w.areas.calls.popped.retain(|popped| popped != tile);
}

/// What `tile` shows now, `corner` saying whose screen it is the way the
/// corner does ("{}'s screen") instead of a card's ("{}'s Stream").
pub fn source<'a>(w: &'a Window, tile: &Focus, corner: bool) -> Option<Source<'a>> {
    let voice = &w.client.state().voice;
    let frames = &w.call_video;
    match tile {
        Focus::OwnScreen => {
            let sharing = voice.sharing.as_ref()?;
            let own = voice.participants.iter().find(|person| person.local);
            let title = match (&sharing.source_title, own) {
                (Some(title), _) => title.to_string(),
                (None, Some(own)) if !corner => i18n::fill(tr("{}'s Stream"), &[&own.user]),
                _ => tr("Your screen").to_owned(),
            };
            Some(Source {
                pixels: frames.share_frame.as_ref(),
                title,
                status: share_status(voice).to_owned(),
                live: sharing.phase == SharePhase::Live,
                viewers: stage::stream_viewers(voice, &sharing.viewers, None),
                stop: Some((tr("Stop sharing"), Command::StopLive)),
                watch: None,
            })
        }
        Focus::Stream(id) => {
            let person = voice.participants.iter().find(|person| &person.id == id)?;
            let watching = voice.watching.iter().find(|watching| &watching.user == id);
            let name = watching.map_or(person.user.as_str(), |watching| watching.name.as_str());
            let title = i18n::fill(
                if corner {
                    tr("{}'s screen")
                } else {
                    tr("{}'s Stream")
                },
                &[&name],
            );
            Some(Source {
                pixels: frames.watching_frames.get(id),
                title,
                status: watching.map(watch_status).unwrap_or_default(),
                live: false,
                viewers: watching
                    .and_then(|w| stage::stream_viewers(voice, &w.viewers, Some(&w.user))),
                stop: watching.map(|_| (tr("Stop watching"), Command::StopWatching(id.clone()))),
                watch: watching.is_none().then(|| id.clone()),
            })
        }
        Focus::Person(id) => {
            let person = voice.participants.iter().find(|person| &person.id == id)?;
            Some(Source {
                pixels: frames.participant_frames.get(id),
                title: person.user.clone(),
                status: stage::status(person).to_owned(),
                live: false,
                viewers: None,
                stop: None,
                watch: None,
            })
        }
    }
}

/// The picture of `source`, `width` by `height`, or what it says instead.
pub fn picture(w: &Window, source: &Source<'_>, width: f32, height: f32) -> El {
    let look = &w.look;
    match source.pixels {
        Some(pixels) => el().size(width, height).pixels_fit(pixels, SurfaceFit::Fit),
        None => col().size(width, height).center().px(16.0).child(
            text(&source.status)
                .font(type_::ROW)
                .color(look.secondary)
                .wrap(),
        ),
    }
}

/// The cards, one for each tile popped out, stepped down and across: those
/// that stay on top over the call's popups, or under them.
pub fn overlay(w: &Window, out: &mut Vec<El>, on_top: bool) {
    if !w.client.state().voice.active() {
        return;
    }
    for (index, tile) in w.areas.calls.popped.iter().enumerate() {
        if w.areas.calls.on_top.contains(tile) != on_top {
            continue;
        }
        if let Some(card) = card(w, tile, index, on_top) {
            out.push(card);
        }
    }
}

fn card(w: &Window, tile: &Focus, index: usize, on_top: bool) -> Option<El> {
    let look = &w.look;
    let source = source(w, tile, false)?;
    let (width, height) = PICTURE;
    let offset = 96.0 + OFFSET * index as f32;
    let back = tile.clone();
    let mut bar = row()
        .w_full()
        .h(TITLE)
        .px(8.0)
        .gap(6.0)
        .items_center()
        .child(
            text(&source.title)
                .font(type_::NAME)
                .color(look.text)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        );
    if source.live {
        bar = bar.child(pill(tr("LIVE"), look.danger, look.on_danger));
    }
    if let Some(viewers) = &source.viewers {
        bar = bar.child(text(viewers).font(type_::SMALL).color(look.muted));
    }
    let (pin, pin_words) = (
        tile.clone(),
        if on_top {
            tr("Remove From Top")
        } else {
            tr("Stay On Top")
        },
    );
    bar = bar.child(glass(
        look,
        format!("voice/popout/{index}/top"),
        pin_words,
        move |w| {
            let kept = &mut w.areas.calls.on_top;
            if let Some(at) = kept.iter().position(|tile| tile == &pin) {
                kept.remove(at);
            } else {
                kept.push(pin.clone());
            }
        },
    ));
    bar = bar.child(glass(
        look,
        format!("voice/popout/{index}/return"),
        tr("Return to Yapfast"),
        move |w| {
            bring_back(w, &back);
            w.areas.calls.on_top.retain(|tile| tile != &back);
        },
    ));
    let mut picture = el()
        .size(width, height)
        .fill(rgb(0x000000))
        .child(picture(w, &source, width, height));
    if let Some(user) = source.watch.clone() {
        picture = picture.child(
            col().absolute(0.0, 0.0).size(width, height).center().child(
                pill(tr("Watch Stream"), look.danger, look.on_danger)
                    .key(format!("voice/popout/{index}/watch"))
                    .role("button")
                    .label(tr("Watch Stream"))
                    .focusable(true)
                    .on_press(move |w: &mut Window| {
                        w.dispatch(Action::Voice(Command::Watch(user.clone())));
                    }),
            ),
        );
    } else if let Some((words, command)) = source.stop {
        picture = picture.child(row().absolute(0.0, 4.0).w(width - 8.0).justify_end().child(
            glass(
                look,
                format!("voice/popout/{index}/stop"),
                words,
                move |w| w.dispatch(Action::Voice(command.clone())),
            ),
        ));
    }
    Some(
        col()
            .key(format!("voice/popout/{index}"))
            .absolute(offset, offset)
            .w(width)
            .radius(8.0)
            .clip_rounded(8.0)
            .fill(look.raised)
            .border(1.0, look.line)
            .child(bar)
            .child(picture),
    )
}
