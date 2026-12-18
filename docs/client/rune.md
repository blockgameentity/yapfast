# The Rune window

Yapfast's window is moving from iced to [Rune](https://github.com/anomalyco/rune),
a GPU-rendered Rust UI framework with its own layout, text, windowing and
headless tooling. The new window is
[`crates/yapfast-rune`](../../crates/yapfast-rune). It drives `yapfast-core`
the same way the iced window does (`Action`s in, `AppState` and the
backend's events out; see [architecture](../architecture.md)), so drafts,
sending, history and the network stay the core's and the window only draws
them. Rune is opt-in. The
iced window stays the default.

The same local preview in Iced (left) and Rune (right) at 1120×760.

![The two windows showing the general channel](../images/rune-comparison.webp)

## Running it

The root crate's `rune` feature builds the Rune window beside the iced one,
and `YAPFAST_UI=rune` chooses it for a start:

```sh
nix develop path:./nix --command cargo build --locked --profile fast --features rune
YAPFAST_UI=rune ./target/fast/yapfast --preview
```

Without the variable the same build opens the iced window. The Rune window
has none of the desktop around it yet (`src/rune_window.rs` starts it before
the desktop's `Shell` is made): no tray, notifications, keybinds, updates or
single-instance hand-over.

### Headless, for screenshots and checks

Rune renders a window headless with its real renderer and layout, on a
virtual clock, with no display. A build that isn't a debug one needs
`yapfast-rune`'s `tooling` feature for it, and Yapfast passes Rune its flags
from `YAPFAST_RUNE_ARGS`, as Yapfast owns its command line:

```sh
cargo build --locked --profile fast --features rune,yapfast-rune/tooling
YAPFAST_UI=rune YAPFAST_RUNE_ARGS="--snap shot.png --settle --size 1120x760" \
  ./target/fast/yapfast --preview --data-dir .local/rune-preview
```

Against the fake Discord, so nothing reaches Discord, start
`bun testing/fake_discord.ts --port PORT` and set
`YAPFAST_DISCORD_TEST_SERVER=http://127.0.0.1:PORT` (with
`YAPFAST_DISCORD_TEST_UNLINKED=1` for the sign-in screen). The backend's
events come in real time, so add `--realtime --at 4` to snap once they
did. `--script steps.json` drives it: steps name elements by key, such as
`{"t": 2.5, "type": "tap", "key": "rail/discord:1400000000000000100"}` to open
the fake's server, `"composer"` for the composer, and
`{"type": "key", "name": "Enter"}` to send. `--tree tree.json` writes the
element tree with every key. Unset `WAYLAND_DISPLAY` and `DISPLAY` for such
runs: a failed start then can't open the crash dialog on the desktop.

`cargo test --locked --profile fast -p yapfast-rune` runs the window headless
on the core’s preview
(`src/tests.rs`), pressing and typing as a person would.

## How it's built

- `lib.rs` starts the core's client (the preview, a saved session, or
  nothing for the sign-in screen) and runs Rune's `App` on it.
- `client.rs` is the loop between the core and the backend: `dispatch` and
  `apply` run the core and carry out its effects. Effects of parts not ported
  yet (sounds, notifications, the clipboard, plugins) are dropped there.
- `pump.rs` carries the backend's events and linking's progress to the
  window's thread: a task per stream receives on the core's Tokio runtime,
  hands batches to a channel and wakes Rune. Rune calls the window's `poll`,
  which applies them. Nothing polls on a timer, so an idle window does no
  work. A new backend's stream replaces the last one's, whose late events
  are dropped.
- `window.rs` is the window's state: the client, the composer's and the
  token field's `TextEdit`s, the QR code's picture and the lists. `poll`
  takes in events, then keeps the composer and the core's draft in step:
  typing sends `Action::SetDraft`; a new room (`selection_version`) or a
  draft the core changed itself (a sent message's, once the network took
  it) replaces the composer's text.
- `lists.rs` works out what the rail and the sidebar list only when the
  core's rooms or servers change (`list_changes`) or another place opens,
  sharing the core's rooms by `Arc`.
- `pictures.rs` installs the core’s pixel buffer before starting the backend.
  Each decoded vector moves into an `Arc<[u8]>` with one conversion copy.
  The first row to draw it creates a Rune handle sharing those bytes.
  Rune’s visible row ranges drive DM and author avatar requests, attachment
  decoding and history paging. Visibility alone does not mark a room read.
- `look.rs` reads the core's built-in themes (`yapfast_core::theme`), the
  same colours the iced window draws, into Rune's.
- `view/` draws: `signin.rs`, `rail.rs`, `channels.rs`, `conversation.rs`
  (the header and the composer), `timeline.rs`, `members.rs`, `profile.rs`,
  `friends.rs`, `requests.rs` and the small shared pieces in `kit.rs`. The
  sidebar, timeline, member list and friends list are `virtual_rows`, which
  build only the rows in view; the timeline follows the newest message while
  it's scrolled to the end.

Keep each file under 600 lines (`AGENTS.md`): an area grows into a folder
of modules, as `view/` is, rather than one long file.

## What it does so far

- Sign-in: linking Discord by QR code (drawn from the core's address once
  per code), a pasted token, the keyring question, the captcha, and the
  local preview.
- The rail: Direct Messages and the servers with their mention counts,
  with icons or fallback initials.
- The sidebar: a server's channels under their categories, or the DMs
  with **Friends** and **Requests** screens, unread and mention marks,
  DM avatars and the account’s picture.
- The conversation: its header, its messages grouped by sender, replies'
  first line, reactions as emoji or `:name:`, "(edited)", author avatars,
  inline attachment previews, typing indicators and per-room drafts.
  Return sends the message. Earlier history loads near the top, with a
  button to retry.
- Message bodies and embeds share the core’s Markdown parser with Iced.
  Rune lays out headings, quotes, lists, inline styles, fenced code and
  coloured mentions. Channel mentions open accessible rooms, user mentions
  and author avatars open profiles, and a web link asks before opening the
  browser while showing its actual destination.
- Select a text or attachment spoiler to reveal just that spoiler. Switching
  rooms covers it again. Blocked and ignored messages stay collapsed until
  you choose Show Message.
- Right-click a message or choose **More** on its row to reply, react
  with 👍, edit or request deletion where permitted. Select a reaction
  to toggle it. The inline editor leaves the draft and reply intact.
  Return saves the edit. Deleting a message requires confirmation.
- The member list toggles from the channel header, virtualizes large
  Discord member lists using Discord's row positions for unloaded rows,
  reports visible ranges and avatars on demand, and opens a person's
  profile on click or a compact action bar on right-click.
- Profile cards open beside the conversation or Friends list (and toggle
  from a 1-on-1 DM header), showing banners, avatars with presence, bio
  Markdown, roles, badges, connections, mutual servers and friends,
  editable private notes, and message / friend / block actions with
  confirmation.
- The **Friends** screen supports Online, All, Blocked, search filtering,
  messaging, opening profiles and Add Friend; **Requests** lists incoming
  friend and message requests, sent requests and collapsible spam.

The fake Discord server with `--extra 100 --images 3` supplies an image
for every third extra message in the general channel.

![Markdown and inline previews in the Rune timeline](../images/rune-attachments.webp)

POST to the fake’s `/_control/embeds` endpoint to see article previews and
the status bot’s card with a thumbnail, code and inline fields.

![The status bot’s card in Rune](../images/rune-embeds.webp)

## Still to port

In about the order they come, each with its iced module as the reference:

1. Animated avatars, group DM composites, the attachment viewer and
   downloads. Inline pictures currently show the first frame.
2. Remaining message features include custom emoji pictures, polls,
   interactive bot components, role cards, forwarding, pins and search.
3. Full profile modals, cosmetics/frames, server discovery, and remaining
   server/channel/member moderation menus (`profile/full.rs`, `menus.rs`,
   `place_menus.rs`, `person_menu.rs`).
4. The composer in full: uploads, the expression picker, mentions and
   commands (`composer.rs`, `picker/`, `suggest.rs`, `commands.rs`).
5. Calls, video and streams (`call/`, `video.rs`, `playback.rs`).
6. Settings and server and channel settings (`settings/`,
   `server_settings/`), dialogs (`dialogs.rs` and the rest), themes and
   their packages (`themes.rs`), the yapfast-iced-kit pieces they need, and
   translations' fonts.
7. The desktop: the `Desktop` the root crate gives the window (tray,
   notifications, links, keybinds, updates, the window's place), with
   Rune's own tray, notifications and single instance where they fit.
8. Plugins' screens, slots and overlays.
9. Then the Rune window becomes the default, and `yapfast-iced`,
   `yapfast-iced-kit` and the iced patches under `vendor/` go.
