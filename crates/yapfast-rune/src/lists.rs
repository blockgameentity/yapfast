//! What the rail and the sidebar list, worked out from the core's rooms
//! and servers only when they change (`AppState::list_changes`) or another
//! place opens, rather than on every frame. Rows share the core's rooms by
//! `Arc`.

use std::{collections::HashMap, sync::Arc};

use yapfast_core::{
    application::{AppState, Navigation},
    chat::ChatRoom,
};

/// One row of the sidebar: a category's heading or a room.
pub enum Row {
    Heading(String),
    Room(Arc<ChatRoom>),
    /// What the list says when it has no rows.
    Empty(&'static str),
    /// Show All, or Hide Voice Channels while they all show.
    VoiceToggle(bool),
}

#[derive(Default)]
pub struct Lists {
    /// What the lists were made from.
    made_from: Option<(u64, Navigation)>,
    /// The open place's rows, in order.
    pub rows: Vec<Row>,
    /// Each server's mentions, by its id, and the DMs'.
    pub server_mentions: HashMap<String, u64>,
    pub dm_mentions: u64,
    /// The DM filter or the search that narrows the rows, and whether the
    /// open server lists all its voice channels.
    query: String,
    voice_all: bool,
}

impl Lists {
    /// Makes the lists again when the rooms, the servers or the open place
    /// changed.
    pub fn follow(&mut self, state: &AppState) -> bool {
        if self.made_from.as_ref().is_some_and(|(version, place)| {
            *version == state.list_changes && *place == state.navigation
        }) {
            return false;
        }
        self.made_from = Some((state.list_changes, state.navigation.clone()));
        let rooms: HashMap<&str, &Arc<ChatRoom>> = state
            .rooms
            .iter()
            .map(|room| (room.id.as_str(), room))
            .collect();
        self.server_mentions = state
            .servers
            .iter()
            .map(|server| {
                let mentions = server
                    .channels
                    .iter()
                    .filter_map(|id| rooms.get(id.as_str()))
                    .map(|room| room.mentions)
                    .sum();
                (server.id.clone(), mentions)
            })
            .collect();
        self.dm_mentions = state
            .rooms
            .iter()
            .filter(|room| room.direct)
            .map(|room| room.mentions)
            .sum();
        self.rows = crate::sidebar_rows::rows(state, &rooms, &self.query, self.voice_all);
        true
    }

    /// Narrows the rows by `query` and lists all voice channels or not;
    /// true when that changed what the rows are made from.
    pub fn options(&mut self, query: &str, voice_all: bool) -> bool {
        if self.query == query && self.voice_all == voice_all {
            return false;
        }
        query.clone_into(&mut self.query);
        self.voice_all = voice_all;
        self.made_from = None;
        true
    }
}
