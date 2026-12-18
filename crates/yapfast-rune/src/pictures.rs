//! Decoded straight RGBA lives with the core's picture. Rune gets a stable
//! handle on first display, shared by every row showing that picture.

use std::{
    ops::Range,
    sync::{Arc, OnceLock},
};

use rune::{El, Pixels, SurfaceFit, el};
use yapfast_core::{
    application::Action,
    chat::{self, Picture, PixelBuffer},
};

use crate::{lists::Row, window::Window};

struct Shared {
    bytes: Arc<[u8]>,
    handle: OnceLock<Pixels>,
}

impl PixelBuffer for Shared {
    fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

pub fn install() {
    chat::set_pixel_buffers(|_, _, bytes| {
        Box::new(Shared {
            bytes: bytes.into(),
            handle: OnceLock::new(),
        })
    });
}

pub fn image(picture: &Picture) -> Option<El> {
    image_fit(picture, SurfaceFit::Fit)
}

pub fn image_fit(picture: &Picture, fit: SurfaceFit) -> Option<El> {
    let source = picture.rgba.buffer::<Shared>()?;
    let pixels = source
        .handle
        .get_or_init(|| Pixels::from_shared(picture.width, picture.height, source.bytes.clone()));
    Some(el().pixels_fit(pixels, fit))
}

impl Window {
    pub fn icon(&self, address: Option<&str>, side: f32, radius: f32) -> Option<El> {
        let picture = self.client.state().pictures.get(address?)?;
        Some(
            image_fit(picture, SurfaceFit::Fill)?
                .size(side, side)
                .radius(radius),
        )
    }

    pub fn banner(&self, address: Option<&str>, height: f32) -> Option<El> {
        let picture = self.client.state().pictures.get(address?)?;
        Some(image_fit(picture, SurfaceFit::Fill)?.w_full().h(height))
    }

    pub fn rail_pictures(&mut self) {
        let state = self.client.state();
        let wanted = state
            .servers
            .iter()
            .filter_map(|s| s.icon.as_deref())
            .chain(state.account_avatar.as_deref());
        let urls = self.missing(wanted);
        self.load(urls);
    }

    pub fn profile_pictures(&mut self) {
        let Some(view) = self.client.state().profile.as_ref() else {
            self.profile_pictures = std::sync::Weak::new();
            return;
        };
        if std::ptr::eq(self.profile_pictures.as_ptr(), Arc::as_ptr(view)) {
            return;
        }
        self.profile_pictures = Arc::downgrade(view);
        if self.client.state().preview {
            return;
        }
        let profile = &view.profile;
        let wanted = profile
            .avatar
            .as_deref()
            .into_iter()
            .chain(profile.banner.as_deref())
            .chain(profile.server_icon.as_deref())
            .chain(profile.badges.iter().map(|b| b.icon.as_str()))
            .chain(profile.servers.iter().filter_map(|s| s.icon.as_deref()))
            .chain(profile.friends.iter().filter_map(|f| f.avatar.as_deref()));
        let urls = self.missing(wanted);
        self.load(urls);
    }

    pub fn sidebar_visible(&mut self, range: Range<usize>) -> bool {
        let rows = self.lists.rows.get(range).unwrap_or_default();
        let mut wanted = Vec::new();
        for row in rows {
            if let Row::Room(room) = row
                && room.direct
            {
                if let Some(url) = room.avatar.as_deref() {
                    wanted.push(url);
                } else if let Some(group) = &room.group_avatars {
                    wanted.push(group[0].avatar.as_str());
                    wanted.push(group[1].avatar.as_str());
                }
            }
        }
        let urls = self.missing(wanted.into_iter());
        self.load(urls);
        false
    }

    pub(crate) fn missing<'a>(&self, addresses: impl Iterator<Item = &'a str>) -> Vec<String> {
        let app = &self.client.app;
        let mut urls = Vec::new();
        for url in addresses {
            if !url.is_empty()
                && !app.picture_requested(url)
                && !app.state.pictures.contains_key(url)
            {
                urls.push(url.to_owned());
            }
        }
        urls
    }

    pub(crate) fn load(&mut self, urls: Vec<String>) {
        if !urls.is_empty() {
            self.dispatch(Action::LoadPictures(urls));
        }
    }

    /// Keep a six-row margin for previews, as the Iced window does.
    /// Crossing the end of the viewport doesn't imply keyboard focus, so
    /// this report alone never marks messages read.
    pub fn timeline_visible(&mut self, range: Range<usize>) -> bool {
        let state = self.client.state();
        let Some(room) = state.selected.as_ref() else {
            return false;
        };
        let len = state.messages.len();
        if state.preview || range.is_empty() || range.end > len {
            return false;
        }
        let near =
            &state.messages[range.start.saturating_sub(6)..range.end.saturating_add(6).min(len)];
        let urls = self.missing(near.iter().flat_map(|m| {
            m.avatar
                .as_deref()
                .into_iter()
                .chain(m.emoji.iter().map(|e| e.picture.as_str()))
        }));
        let report = Action::VisibleMessages {
            room: room.clone(),
            items: near.iter().map(|m| m.item.clone()).collect(),
            at_end: range.end == len,
        };
        self.dispatch(report);
        self.load(urls);
        let state = self.client.state();
        if range.start < 5
            && !state.loading_history
            && !state.history_start
            && !state.history_failed
        {
            self.dispatch(Action::Earlier);
            return self.client.state().loading_history;
        }
        if range.end + 5 >= len
            && state.detached
            && state.room_ready
            && !state.loading_later
            && !state.later_failed
        {
            self.dispatch(Action::Later);
            return self.client.state().loading_later;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_share_the_decoded_bytes_and_the_same_rune_handle() {
        install();
        let picture = Picture {
            width: 1,
            height: 1,
            rgba: chat::Pixels::new(1, 1, vec![1, 2, 3, 255]),
            animation: None,
        };
        let shared = picture.rgba.buffer::<Shared>().unwrap();
        assert!(shared.handle.get().is_none());
        let _first = image(&picture).unwrap();
        let handle = shared.handle.get().unwrap();
        let _second = image(&picture).unwrap();
        assert_eq!(
            handle.with_rgba(|_, _, bytes| bytes.as_ptr()),
            Some(shared.bytes.as_ptr())
        );
        assert_eq!(Arc::strong_count(&shared.bytes), 2);
    }
}
