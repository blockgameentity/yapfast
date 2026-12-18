//! Discord's own links, opened in Yapfast rather than the browser: a link
//! clicked in a message, and one a later start of Yapfast handed over
//! (`discord:` links the desktop registered, `--open-link`).

use yapfast_core::{
    application::{Action, AppState, Navigation},
    discord::{self, DiscordRoute},
    links,
};

/// What one of Discord's own links does here; none for a link the core
/// can't open now, which goes to the browser instead.
pub fn discord_action(state: &AppState, link: &str) -> Option<Action> {
    let route = discord::discord_route(links::masked(link).unwrap_or(link))
        .filter(|route| state.opens_discord_route(route))?;
    Some(match route {
        DiscordRoute::Invite { code } => Action::OpenInviteLink(code),
        DiscordRoute::DirectMessages => Action::Navigate(Navigation::DirectMessages),
        DiscordRoute::Server { guild } => {
            Action::Navigate(Navigation::Server(discord::server_id(&guild)))
        }
        DiscordRoute::Channel { guild, channel } => {
            Action::Open(discord::room_id(&guild, &channel))
        }
        DiscordRoute::Message {
            guild,
            channel,
            message,
        } => Action::JumpInRoom {
            room: discord::room_id(&guild, &channel),
            item: format!("d:{message}"),
        },
        DiscordRoute::User { user } => Action::ShowProfile { user, large: false },
        DiscordRoute::Authorize { query } => Action::OpenOAuthLink(query),
        DiscordRoute::Gift { code } => Action::OpenGiftLink(code),
        DiscordRoute::Event { guild, event } => Action::OpenEventLink { guild, event },
        // Plugins aren't in the Rune window yet.
        DiscordRoute::PluginSignIn { .. } => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_the_core_cannot_open_goes_to_the_browser() {
        let state = AppState::default();
        assert!(discord_action(&state, "https://example.com/").is_none());
    }
}
