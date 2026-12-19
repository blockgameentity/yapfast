//! The times messages show: when each was sent, on the clock Settings chose
//! (Auto, 12-hour or 24-hour, with or without seconds), as the core words
//! them for the day.

use yapfast_core::chat::ChatMessage;

use crate::window::Window;

impl Window {
    /// Whether times show on a 12-hour clock: Settings' choice, or the
    /// system's while it's Auto.
    pub(crate) fn twelve_hour(&self) -> bool {
        self.prefs
            .get::<bool>("twelve_hour_clock")
            .unwrap_or_else(crate::system_clock::twelve_hour)
    }

    /// When `message` was sent, as its author line says it: the core's own
    /// words for one without a time.
    pub(crate) fn sent_time(&self, message: &ChatMessage) -> String {
        if message.timestamp == 0 {
            return message.time.clone();
        }
        yapfast_core::clock::sent(
            message.timestamp,
            yapfast_core::clock::now_ms() / 1000,
            self.twelve_hour(),
            self.prefs.flag("clock_seconds", false),
        )
    }
}
