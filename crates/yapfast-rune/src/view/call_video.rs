//! Video call tiles, camera preview, screen share preview, and watched remote
//! streams. Frames arrive from `yapfast_core::picture::Feed` (cameras) and
//! `yapfast_core::frames::Frames` (screen shares).

use std::{any::Any, collections::HashMap};

use rune::{El, Pixels, SurfaceFit, col, el, row, text};
use yapfast_core::{
    application::Action,
    i18n::tr,
    picture::{self, Feed, FrameBuffer},
    voice::{self, Resolution, Sharing, StreamQuality, Watching},
};

use super::kit::{Kind, small_button};
use crate::{
    look::{Look, rgb, type_},
    window::Window,
};

struct Frame {
    size: (u32, u32),
    pixels: Vec<u8>,
}

impl FrameBuffer for Frame {
    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }
}

/// Installs the RGBA frame buffer factory so `Feed::take` can hand decoded
/// camera frames straight to Rune.
pub fn install_frames() {
    picture::set_frame_buffers(|width, height| {
        Box::new(Frame {
            size: (width, height),
            pixels: vec![0; width as usize * height as usize * 4],
        })
    });
}

fn take_feed_frame(feed: &Feed) -> Option<Pixels> {
    feed.take(|buffer| {
        let frame = (buffer as &dyn Any).downcast_ref::<Frame>()?;
        Some(Pixels::from_rgba(
            frame.size.0,
            frame.size.1,
            frame.pixels.clone(),
        ))
    })
    .flatten()
}

#[derive(Default)]
pub struct CallVideoUi {
    /// Preview camera feed requested by Settings → Voice & Video.
    pub preview_feed: Option<Feed>,
    pub preview_frame: Option<Pixels>,
    /// Live camera frames keyed by participant ID.
    pub participant_frames: HashMap<String, Pixels>,
    /// Live preview frame of this account's shared screen.
    pub share_frame: Option<Pixels>,
    /// Live frames of watched remote streams keyed by participant ID.
    pub watching_frames: HashMap<String, Pixels>,
}

impl Window {
    /// Handles queued device-listing and camera-preview effects from the core
    /// and pulls any newly arrived camera/stream frames. Returns true when a
    /// new frame arrived.
    pub(crate) fn sync_call_video(&mut self) -> bool {
        if self.client.take_list_devices() {
            let runtime = self.client.runtime().clone();
            self.pump.list_devices(&runtime);
            // Also ask the active voice backend to refresh devices.
            self.client.dispatch(Action::Voice(voice::Command::Devices));
        }
        if let Some(next) = self.client.take_preview_camera() {
            self.call_video.preview_feed = next.map(|(_, feed)| {
                feed.show_at(Some((480, 270)));
                feed
            });
            self.call_video.preview_frame = None;
        }

        let mut changed = false;
        if let Some(feed) = self.call_video.preview_feed.as_ref()
            && let Some(pixels) = take_feed_frame(feed)
        {
            self.call_video.preview_frame = Some(pixels);
            changed = true;
        }

        let voice = &self.client.state().voice;
        if !voice.active() {
            if !self.call_video.participant_frames.is_empty()
                || self.call_video.share_frame.is_some()
                || !self.call_video.watching_frames.is_empty()
            {
                self.call_video.participant_frames.clear();
                self.call_video.share_frame = None;
                self.call_video.watching_frames.clear();
                changed = true;
            }
            return changed;
        }

        let active_video_ids: Vec<String> = voice
            .participants
            .iter()
            .filter(|p| p.video.is_some())
            .map(|p| p.id.clone())
            .collect();
        self.call_video
            .participant_frames
            .retain(|id, _| active_video_ids.contains(id));
        for person in &voice.participants {
            if let Some(feed) = &person.video {
                feed.show_at(Some((480, 270)));
                if let Some(pixels) = take_feed_frame(feed) {
                    self.call_video
                        .participant_frames
                        .insert(person.id.clone(), pixels);
                    changed = true;
                }
            }
        }

        if let Some(sharing) = &voice.sharing {
            sharing.frames.want(640, 360);
            if let Some(pixels) = sharing
                .frames
                .take(|w, h, rgba| Pixels::from_rgba(w, h, rgba.to_vec()))
            {
                self.call_video.share_frame = Some(pixels);
                changed = true;
            }
        } else if self.call_video.share_frame.take().is_some() {
            changed = true;
        }

        let watching_ids: Vec<String> = voice.watching.iter().map(|s| s.user.clone()).collect();
        self.call_video
            .watching_frames
            .retain(|id, _| watching_ids.contains(id));
        for stream in &voice.watching {
            if let Some(frames) = &stream.frames {
                frames.want(640, 360);
                if let Some(pixels) =
                    frames.take(|w, h, rgba| Pixels::from_rgba(w, h, rgba.to_vec()))
                {
                    self.call_video
                        .watching_frames
                        .insert(stream.user.clone(), pixels);
                    changed = true;
                }
            }
        }
        changed
    }
}

/// Active screen share, watched remote streams, and live camera video tiles
/// rendered above the participant list in the voice stage.
pub fn media_section(w: &Window) -> Option<El> {
    let look = &w.look;
    let voice = &w.client.state().voice;
    let has_share = voice.sharing.is_some();
    let has_watching = !voice.watching.is_empty();
    let video_people: Vec<_> = voice
        .participants
        .iter()
        .filter(|p| p.video.is_some())
        .collect();
    if !has_share && !has_watching && video_people.is_empty() {
        return None;
    }

    let mut section = col().key("voice/media").w_full().gap(12.0).pb(12.0);
    if let Some(sharing) = &voice.sharing {
        section = section.child(share_tile(w, look, sharing));
    }
    if !voice.watching.is_empty() {
        let mut streams = row().w_full().gap(10.0).wrap();
        for stream in &voice.watching {
            streams = streams.child(watching_tile(w, look, stream));
        }
        section = section.child(streams);
    }
    if !video_people.is_empty() {
        let mut grid = row().w_full().gap(10.0).wrap();
        for person in video_people {
            let surface = w
                .call_video
                .participant_frames
                .get(&person.id)
                .map(|px| {
                    el().pixels_fit(px, SurfaceFit::Fit)
                        .size(260.0, 146.0)
                        .radius(6.0)
                })
                .unwrap_or_else(|| {
                    el().size(260.0, 146.0)
                        .radius(6.0)
                        .fill(rgb(0x111214))
                        .center()
                        .child(text(&person.user).font(type_::SMALL).color(look.secondary))
                });
            grid = grid.child(
                col()
                    .key(format!("voice/video/{}", person.id))
                    .padding(6.0)
                    .gap(4.0)
                    .radius(8.0)
                    .fill(look.raised)
                    .child(surface)
                    .child(
                        text(&person.user)
                            .font(type_::SMALL)
                            .color(look.text)
                            .truncate(),
                    ),
            );
        }
        section = section.child(grid);
    }
    Some(section)
}

fn share_tile(w: &Window, look: &Look, sharing: &Sharing) -> El {
    let surface = w
        .call_video
        .share_frame
        .as_ref()
        .map(|px| {
            el().pixels_fit(px, SurfaceFit::Fit)
                .w_full()
                .h(200.0)
                .radius(6.0)
        })
        .unwrap_or_else(|| {
            el().w_full()
                .h(160.0)
                .radius(6.0)
                .fill(rgb(0x111214))
                .center()
                .child(
                    text(sharing.source_title.as_deref().unwrap_or("Sharing screen"))
                        .font(type_::ROW)
                        .color(look.secondary),
                )
        });
    let res = sharing.resolution;
    let res_label = match res {
        Resolution::P480 => "480p",
        Resolution::P720 => "720p",
        Resolution::P1080 => "1080p",
        Resolution::P1440 => "1440p",
        Resolution::Source => "Source",
    };
    let viewers = if sharing.viewers.is_empty() {
        String::new()
    } else {
        format!(" · {} watching", sharing.viewers.len())
    };
    col()
        .key("voice/sharing")
        .w_full()
        .padding(8.0)
        .gap(6.0)
        .radius(8.0)
        .fill(look.raised)
        .child(surface)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    text(format!("LIVE · {res_label}{viewers}"))
                        .font(type_::SMALL)
                        .color(look.danger)
                        .grow(1.0),
                )
                .child(small_button(
                    look,
                    "voice/share-switch",
                    tr("Switch"),
                    Kind::Plain,
                    |w| w.dispatch(Action::Voice(voice::Command::SwitchLive)),
                ))
                .child(small_button(
                    look,
                    "voice/share-stop",
                    tr("Stop"),
                    Kind::Danger,
                    |w| w.dispatch(Action::Voice(voice::Command::StopLive)),
                )),
        )
}

fn watching_tile(w: &Window, look: &Look, stream: &Watching) -> El {
    let surface = w
        .call_video
        .watching_frames
        .get(&stream.user)
        .map(|px| {
            el().pixels_fit(px, SurfaceFit::Fit)
                .size(360.0, 202.0)
                .radius(6.0)
        })
        .unwrap_or_else(|| {
            el().size(360.0, 202.0)
                .radius(6.0)
                .fill(rgb(0x111214))
                .center()
                .child(
                    text(if stream.opening {
                        tr("Loading...")
                    } else {
                        &stream.name
                    })
                    .font(type_::SMALL)
                    .color(look.secondary),
                )
        });
    let stop_id = stream.user.clone();
    col()
        .key(format!("voice/watching/{}", stream.user))
        .padding(8.0)
        .gap(6.0)
        .radius(8.0)
        .fill(look.raised)
        .child(surface)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    text(format!("{} — LIVE", stream.name))
                        .font(type_::SMALL)
                        .color(look.text)
                        .grow(1.0)
                        .truncate(),
                )
                .child(small_button(
                    look,
                    format!("voice/stop-watch/{}", stream.user),
                    tr("Stop"),
                    Kind::Plain,
                    move |w| {
                        w.dispatch(Action::Voice(voice::Command::StopWatching(stop_id.clone())));
                    },
                )),
        )
}

/// Camera preview box for Settings → Voice & Video.
pub fn camera_preview_card(w: &Window) -> El {
    let look = &w.look;
    let previewing = w.call_video.preview_feed.is_some();
    let surface = w
        .call_video
        .preview_frame
        .as_ref()
        .map(|px| {
            el().pixels_fit(px, SurfaceFit::Fit)
                .size(320.0, 180.0)
                .radius(8.0)
        })
        .unwrap_or_else(|| {
            el().size(320.0, 180.0)
                .radius(8.0)
                .fill(rgb(0x111214))
                .center()
                .child(
                    text(if previewing {
                        tr("Loading...")
                    } else {
                        "Camera preview is off"
                    })
                    .font(type_::SMALL)
                    .color(look.secondary),
                )
        });
    col()
        .key("settings/camera-preview")
        .w_full()
        .gap(6.0)
        .child(
            text("Camera Preview")
                .font(type_::HEADING)
                .color(look.muted),
        )
        .child(surface)
}

/// Default Go Live command using the remembered stream quality.
pub fn go_live_command() -> voice::Command {
    let quality = StreamQuality::default();
    voice::Command::GoLive {
        quality,
        effective_resolution: quality.resolution,
    }
}
