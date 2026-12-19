//! Video call tiles, camera preview, screen share preview, and watched remote
//! streams. Frames arrive from `yapfast_core::picture::Feed` (cameras) and
//! `yapfast_core::frames::Frames` (screen shares).

use std::{any::Any, collections::HashMap};

use rune::{El, Pixels, SurfaceFit, col, el, text};
use yapfast_core::{
    application::Action,
    i18n::tr,
    picture::{self, Feed, FrameBuffer},
    voice,
};

use crate::{
    look::{rgb, type_},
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
