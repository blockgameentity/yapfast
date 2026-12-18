//! What the rail and the sidebar list, worked out from the core's rooms
//! and servers only when they change (`AppState::list_changes`) or another
//! place opens, rather than on every frame. Rows share the core's rooms by
//! `Arc`.

use std::{collections::HashMap, sync::Arc};

use yapfast_core::{
    application::{AppState, Navigation},
    chat::ChatRoom,
    i18n::tr,
};

/// One row of the sidebar: a category's heading or a room.
pub enum Row {
    Heading(String),
    Room(Arc<ChatRoom>),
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
        self.rows = rows(state, &rooms);
        true
    }
}

fn rows(state: &AppState, rooms: &HashMap<&str, &Arc<ChatRoom>>) -> Vec<Row> {
    let mut rows = Vec::new();
    match &state.navigation {
        Navigation::Server(id) => {
            let Some(server) = state.servers.iter().find(|server| server.id == *id) else {
                return rows;
            };
            let mut category: Option<&str> = None;
            for room in server
                .channels
                .iter()
                .filter_map(|id| rooms.get(id.as_str()))
            {
                if category != Some(room.category.as_str()) {
                    category = Some(room.category.as_str());
                    if !room.category.is_empty() {
                        rows.push(Row::Heading(room.category.to_uppercase()));
                    }
                }
                rows.push(Row::Room(Arc::clone(room)));
            }
        }
        Navigation::DirectMessages => {
            rows.push(Row::Heading(tr("Direct Messages").to_uppercase()));
            rows.extend(
                state
                    .rooms
                    .iter()
                    .filter(|room| room.direct)
                    .map(|room| Row::Room(Arc::clone(room))),
            );
        }
        Navigation::Favorites => rows.push(Row::Heading(tr("Favorites").to_uppercase())),
    }
    rows
}
