//! The permissions a phone asks for as they're needed (docs/client/rune.md,
//! "Compact layout"). The microphone's is asked before the first call: what
//! would join or unmute waits for the answer, then goes ahead, allowed or
//! not, since the core already says "Check permissions" when the microphone
//! won't open. The notifications' (Android 13 and later) is asked once an
//! account is linked.

use yapfast_core::{application::Action, voice::Command};

use crate::window::Window;

/// The action that waited for the microphone's prompt, if one did.
#[derive(Default)]
pub struct Waiting {
    action: Option<Action>,
    /// The notifications' prompt was shown this run.
    notifications_asked: bool,
}

/// Whether `action` opens the microphone: joins a call, or unmutes in one.
fn opens_microphone(action: &Action) -> bool {
    matches!(
        action,
        Action::RequestJoinVoice(_)
            | Action::StartVideoCall(_)
            | Action::AcceptCall(_)
            | Action::Voice(Command::Join(_) | Command::Mute(false))
    )
}

impl Window {
    /// `action`, or none if it waits for the microphone's permission, which
    /// is asked for now.
    pub(crate) fn gate_microphone(&mut self, action: Action) -> Option<Action> {
        if !opens_microphone(&action) || self.around.desktop().microphone_allowed() {
            return Some(action);
        }
        if self.around.permissions.action.replace(action).is_none() {
            self.around.desktop().ask_microphone();
        }
        None
    }

    /// The prompt was answered: what waited goes ahead.
    pub(crate) fn microphone_answered(&mut self) {
        if let Some(action) = self.around.permissions.action.take() {
            self.dispatch_now(action);
        }
    }

    /// Asks for notifications once an account is linked, where the system
    /// wants asking.
    pub(crate) fn ask_notifications(&mut self) {
        let state = self.client.state();
        if self.around.permissions.notifications_asked || state.account.is_none() {
            return;
        }
        self.around.permissions.notifications_asked = true;
        #[cfg(not(desktop))]
        rune_notify::request_permission(|permission| {
            tracing::info!(?permission, "the notification permission");
        });
    }
}
