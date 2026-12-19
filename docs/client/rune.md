| Crash dialog | `crash_dialog.rs`: `rune::MessageDialog` (AppKit's alert, Windows' task dialog, `zenity` or `kdialog` on Linux), shown by the failing process once the window ended, through `crash::report`, with no child process | `src/crash.rs`'s `--crash-dialog` child and `yapfast_iced::show_crash_dialog` draw one where the system has none (Linux without either helper, no display, a headless run): delete at cutover, leaving the log | Rune opens a link only from a window, so the dialog names the bug report's page and offers the report's folder, where the iced dialog opened GitHub at a click. `App::on_panic` recovers a panic in a window's view in the canvas, not a failed process, so it isn't this |
| Blur behind a see-through window | `see_through.rs`: `Tx::set_window_transparent` and `WindowBackdrop` (Wayland `ext-background-effect-v1` with KDE's blur as the older one; Windows 11 Acrylic, Mica, Mica Alt), asked from Appearance's `see_through` in `layout.json`, and at start in `WindowOptions` so the window isn't made again | `src/blur.rs`: delete at cutover | X11's `_KDE_NET_WM_BLUR_BEHIND_REGION` isn't Rune's, so an X11 Rune window stays solid. The grounds' alpha and the frost are drawn by the themes area, which reads `Prefs::see_through` |
| Window icon | `rune::set_app_icon` with the PNG the root crate draws from the SVG, a theme's colours or a picture (`Desktop::window_icon_png`; Windows now has one too) | `src/icon.rs`: the drawing stays; its Windows `HICON` half goes at the cutover | Rune carries an icon only on windows opened after the call, so a changed Appearance icon shows from the next window |
| Restart | still `src/relaunch.rs` | `src/relaunch.rs` | `Tx::relaunch` restarts with the process's own arguments. Yapfast's restart drops `--open-link`, adds `--renderer software` and the GPU-fallback variable after a failed GPU start, and `--no-plugins` in safe mode, after the window has released the data folder, so it stays |
| Window placement | none | `src/window_place.rs` (Windows) | Rune restores a window's frame on macOS only (`remember_frame`); Windows' monitor-aware placement stays until Rune does |
| Idle time | `away.rs`: `rune::power::system_idle_time` first; on Linux, where Rune has none, `idle.rs` asks `Desktop::system_idle` on the blocking pool and the window looks again a quarter second later | `src/idle.rs`: the Windows half goes at the cutover; the Linux half stays until Rune has it | Rune's Linux reading is GNOME's Mutter and `org.freedesktop.ScreenSaver` only. sway, Hyprland, COSMIC and X11 get none from it, so the compositor's `ext-idle-notify-v1` and the X11 screensaver extension stay Yapfast's (a candidate to give to Rune) |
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

Without the variable the same build opens the iced window. The Rune
window draws on the GPU (Rune's `CpuFirst::Gpu`), falling back to Rune's CPU
painter by itself when no GPU starts. Settings → Advanced → Render with the
GPU turns that off from the next start (`software_rendering` in
`layout.json`, its own key, apart from the iced window's `gpu_rendering`),
and `--renderer gpu|software` chooses for one start over the setting. With
software chosen, only the CPU painter draws (`CpuFirst::Only`).
`RUNE_CPU_FIRST` still overrides both, for debugging. `scripts/ui-session`
starts with `--renderer software` unless given `--renderer gpu`.

The Rune window takes the same desktop as the iced window: `src/main.rs`
makes the `Shell` first, and `src/rune_window.rs` hands it over (see
`desktop.rs` below).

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
- `apply.rs` applies Settings' choices to Rune and the desktop when they
  change (see "Settings the window applies").
- `pump.rs` carries the backend's events and linking's progress to the
  window's thread: a task per stream receives on the core's Tokio runtime,
  hands batches to a channel and wakes Rune. Rune calls the window's `poll`,
  which applies them. Nothing polls on a timer, so an idle window does no
  work. A new backend's stream replaces the last one's, whose late events
  are dropped.
- `dialogs.rs` shows the system's file dialogs through Rune's `Tx`
  (`pick_file`, `pick_files`, `pick_save_file`: the XDG FileChooser portal on
  Linux, as `rfd` used, IFileDialog on Windows, NSOpenPanel on macOS, the
  document pickers on Android and iOS; `rfd` is no longer a dependency of
  the crate). A view calls `Window::ask(Ask::…)`, which only queues;
  `poll` holds the `Tx`, so it shows the next dialog, one at a time (a
  later person's ask replaces one still waiting). A dialog gives handles
  (`FileHandle`), which the platforms with no paths need: a handle with a
  path is used where it is, one without (an Android `content://` document)
  is streamed once into `staging.rs`'s folder, off the window's thread, and
  goes on by that path, as the core stages and sends files by path. Saving
  an attachment needs a path (the backend writes to one), so a save place
  with none is logged and left for the mobile port.
- `clipboard.rs` is Ctrl+V and Copy through Rune's clipboard
  (`Tx::clipboard_formats`, `read_clipboard`, `read_clipboard_format`,
  `copy_rich`; on Wayland Rune takes data-control and, on GNOME, the
  window's data device). A paste that isn't text alone stages copied files,
  else a picture as the bytes it was copied as (PNG, GIF, WebP, JPEG in
  that order, so a GIF stays animated), else the PNG Rune makes of a bitmap
  (`CF_DIB`); the picture is saved as `image.<extension>` in the staging
  folder. Copy picture puts the picture's first frame, as PNG, on the
  clipboard. File drops are Rune's per-element `on_drop_files` and
  `on_drop_hover`, whose Wayland data device is Rune's own. The root
  crate's `paste.rs`, `copy.rs`, `drop.rs` and `vendor/smithay-clipboard`
  are for the iced window only: delete them at the cutover.
- `desktop.rs` is the desktop around the window: the root crate's
  `desktop::Shell`, the same the iced window takes, through
  `yapfast_core::desktop::Desktop`, for what Rune doesn't give (later
  starts, updates, the artwork). It starts the tray and notifications
  once Rune gives the waker; what they hear (the tray's menu, a
  notification's click, a later start of Yapfast handing over) comes
  through the pump. Opening, bringing forward and quitting happen on the
  hearing thread through Rune's `AppHandle`, so they work while the window
  is closed into the tray. After each change it shows the core's
  notifications while the window isn't focused, plays its sounds (Settings →
  Sounds' set and volumes, from `layout.json`), copies its pictures (`clipboard.rs`), and
  tells the tray's dot and the Linux launcher's count only when they
  change. Closing the window closes it into the tray where one shows the
  icon and Close to tray is on (Rune keeps running, `App::keep_running`);
  otherwise Yapfast quits.
- `tray.rs` and `notify.rs` are the tray and notifications on Rune, on every
  platform with the same code. The tray is `rune::Tray` (a StatusNotifierItem
  with its dbusmenu on Linux, `Shell_NotifyIcon` on its own thread on
  Windows, an `NSStatusItem` on macOS): its menu is Open Yapfast, Disconnect
  (only in a call, by `set_menu`), Check for updates, Restart Yapfast and
  Quit; the unread dot is a second set of frames, drawn by the root crate's
  resvg code (`Desktop::tray_icons`) and swapped by `set_icon` when the dot
  comes or goes. `TrayEvent::HostChanged` becomes `TrayChoice::Available`, so
  closing into the tray follows whether a host shows the icon (until the bus
  says, the tray counts as shown, as before). A click's xdg-activation token
  (the tray's `Activate`, a notification's `Click::activation_token`) goes to
  `AppHandle::activate`. Notifications are `rune-notify`: `notify::identity`
  gives the process its name, icon and desktop entry before the window opens
  (on Windows the AppUserModelID, with the icon written to
  `notifications/icon.png` in the data folder); each notification is silent,
  carries its conversation, and a click opens it, or a plugin's button on it
  hands over `room\u{1f}button` as the iced window's. A real window uses
  these; the tests' fake desktop (no window) still goes through
  `Desktop::tray` and `Desktop::notifier`, which the iced window also uses and
  which go at the cutover with `src/tray.rs` and `src/notify.rs`.
  Gaps against the iced window: a menu pick has no activation token, so
  Open from the menu can't focus a Wayland window, though clicking the icon
  can; a toast left in the notification centre after Yapfast quit does not
  start it (that needs `Identity::activation("yapfast")` and the installer's
  or Settings' scheme registration, with `rune_notify::click_from_url` on the
  link `--open-link` hands over).
- `updates.rs` looks for releases as the iced window does: at start and
  every six hours with Check for updates on (a wake on Rune's clock, not a
  timer thread), on Check now and the tray's Check for updates, and tells
  of a newer one once in a notification that opens About. Once an update
  is ready, the window ends with `Exit::Update`, and the tray's Restart with
  `Exit::Restart`; `src/rune_window.rs` then finishes the update or starts
  Yapfast again, as `main` does after the iced window.
- `links.rs` opens Discord's own links in Yapfast: one clicked in a
  message, and one a later start handed over, once Discord is online.
- `keybinds/` is push to talk and the Keybinds page: the root crate's
  watcher watches what `layout.json` has (`voice_prefs.rs` reads it, and
  applies the voice settings to the core as the window starts), told again
  only when that changes. `heard.rs` hears the window's own keys by Rune's
  window-wide hooks (`App::on_key_capture`, `on_key_up_capture`, and
  `on_key` for a modifier alone), before whatever has the focus, so a key
  typed in the composer runs keybinds too; each goes to the desktop by scan
  code and on to the window. `record.rs` records a keybind's keys in
  Settings: while it does, every key is its alone and the watcher rests;
  Escape alone stops it, and the keys are kept once all are up, named as
  the iced window names them.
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
- `look.rs` reads a theme's colours (`yapfast_core::theme`), the same
  colours the iced window draws, into Rune's: a built-in theme, one of the
  person's own (`custom_themes`), or an installed package resolved to its
  colours. Rune draws a package's colours alone; its art, fonts, sounds
  and motion are the iced window's.
- `view/` is split into focused modules (each kept under the 600-line cap):
  `signin.rs`, `rail.rs`, `channels.rs`, `conversation.rs`, `timeline.rs`,
  `actions.rs`, `attachment.rs`, `embed.rs`, `markdown.rs`, `poll.rs`,
  `viewer.rs`, `forward.rs`, `panels.rs`, `members.rs`, `profile.rs`,
  `friends.rs`, `requests.rs`, `account.rs`, `switcher.rs`,
  `voice.rs`, `threads.rs`, `new_thread.rs`, `leave_ask.rs`, `aside.rs`,
  `composer_tools.rs`, `new_dm.rs`, `servers.rs`, `discover.rs`,
  `onboarding.rs`, `interactions.rs`, `interaction_modals.rs`, `inbox.rs`,
  `mfa.rs`, `person_dialog.rs` and the shared primitives in `kit.rs`. Right-click menus are described in [menus](menus.md).
  `chrome/` holds the pieces around the timeline that `area/chrome.rs` hooks
  in: the composer (its hint strip, request bar, tooltip buttons and
  formatting preview), the Unreads tab and its Mark All as Read question
  and notification settings, the thread list, Select Friends, system
  notices, Active Now beside the friends list (wide windows only), the
  server tag chip and its card, the `:emoji` suggestions over the composer
  (`emoji_suggest.rs`), search's count, Indexing, bots question and
  Filters button, and the delete, pins and embeds protips and questions. The
  field menu's words (Cut, Copy, Paste, Select All) are set once from
  `tr` by that area.
  `friends_extra.rs` also draws Add Friend's dialog off the friends list.
  `link_dialogs.rs` is the scheduled event, gift and OAuth dialogs (the OAuth one
  picks the server to add to; `LinkUi` keeps its dropdown and the copied address).
  `search_filters/` is the popout under the header's search box (its
  Filters, History, people, channels and answers, a date filter's
  calendar; `area/search.rs` hooks it) and Discord's Filters dialog
  (From, In, Has, Mentions, up to four dates, Author Type, Pinned; Apply
  Filters writes them back into the box, a filter past 512 characters asks
  to go back). The popout's History is kept for the session only.
  `settings/` is User Settings: the frame, the search field and the nav
  by group in `mod.rs`; the iced window's settings table in `catalog/`
  (each setting's name, what it does, the rest behind its info button,
  its card and where a search finds it), the search's results in
  `search.rs`, each card's Reset in `restore.rs`, the rows, switches,
  steppers and choices pages are made of in `form.rs`, the file dialogs
  pages open in `picking.rs` (asked through `dialogs.rs` as `Ask::Settings`;
  what opens comes back as `Inbound::SettingsFiles`), and a module per group of pages
  (`keybinds.rs` the Keybinds page and the keys row Voice shares,
  `voice/` Voice & Video with its mic test, sensitivity meter and camera
  test, `sounds/` Sounds with the soundboard and Streamer Mode,
  `theme/` Appearance, Themes (installed packages with Apply, a 30-second
  try with Keep and Revert, and Turn off theme; the applied package's options under Appearance's Theme options, kept as `theme_options`), the colour editor whose
  colours show as they're typed, and Window's icon, title bar and
  see-through cards, which keep what the iced window reads (what the Rune
  window applies of them is under "Settings the window applies"),
  `about.rs` About and the notice of a release under the sections). Rune
  has no sliders or dropdowns, so volumes and levels are steppers and a
  setting's few options sit side by side. Window's and Advanced's
  switches for starting at sign-in and Discord's links ask the desktop as
  Settings opens, not each frame. `server_settings/` is a folder of its own: the frame, nav and bar in
  `mod.rs`, the controls its pages share in `form.rs`, and a module per
  group of pages. The sidebar, timeline,
  member list and friends list use `virtual_rows`, which build only the
  rows in view; the timeline follows the newest message while it's
  scrolled to the end.

Keep each file under 600 lines (`AGENTS.md`): an area grows into a folder
of modules, as `view/` is, rather than one long file.

## The desktop on Rune

Until the cutover the iced window still takes the root crate's `src/`
modules through `desktop::Shell`. The Rune window takes each concern from
Rune (`rune-shell`, `rune-notify`) where it covers it, so the module stays
only for the iced window and goes with it at the cutover. What each concern
uses now:

| Concern | The Rune window | `src/` left | Gap |
|---|---|---|---|
| Light or dark, reduced motion | `appearance.rs`: `ColorScheme::System`, and what the view reads (`Cx::system_dark`, `Cx::system_reduced_motion`) from Rune's portal watch (GSettings, GTK and `kdeglobals` where there is no portal), the system's own on Windows and macOS, the platform's on iOS and Android | `color_scheme.rs`, `motion.rs`: delete at cutover | none |
| Starting at sign-in | `autostart.rs`: `rune::login_item` writes the entry the iced window and the installer do (Linux `<app id>.desktop`; Windows the `Run` value `Yapfast`) | `autostart.rs`: delete at cutover (`main` still refreshes the entry each start) | Rune says an entry is there, not its arguments, so the tray mode is kept in `layout.json` (`autostart_tray`); an entry with none yet is read once through `Desktop::autostart`. Flatpak's Background portal has no status query, so there the page is hidden |
| Launcher and taskbar badge | `rune::taskbar::set_app_badge` | `taskbar.rs`: delete at cutover | none |

## Settings the window applies

Settings keeps its choices in `layout.json` under the iced window's keys.
`apply.rs` applies them to Rune and the desktop. It looks when
`Prefs::revision` moves (every kept change bumps it), once per change and
only for what differs from what was last applied: while nothing changes,
`Window::poll` makes one comparison and reads no pref, loads no font and
asks Rune for nothing.

| Setting (`layout.json` key) | What the Rune window does |
|---|---|
| Text size in chat (`chat_text_size`, older `text_size`) | `Look::size` (`look.rs`'s `Chat`) scales the message type scale (`body`, `name`, `small`, headings) in one place; the message, markdown and composer views read it, and a row grows with its text. `markdown.rs`'s memo is keyed on it. At 15 px nothing changes. A theme's own colours replace the look, so `sync_prefs` puts the size back each poll (one comparison) |
| Space between message groups (`message_group_spacing`) | The top padding of a message that starts a group (16 px Default, none Compact until chosen) |
| Font files (`ui_font_files`) | Read on a thread (`Inbound::Fonts`), registered with `Tx::add_font`, and put in front of Rune's sans slot (`Tx::set_font_families`, ending in Rune's own `Inter` for the glyphs a file lacks), so the whole window changes at once, with no restart. Code stays in the mono slot and emoji in theirs. Reset puts the sans slot back; a file that isn't a font is named in the note on Appearance. Rune keeps registered bytes in memory (the iced window mapped the files) and has no way to unregister them, so removing a file frees nothing until the next start |
| Font smoothing (`font_smoothing`, older `font_antialiasing`) | `App::font_smoothing` at start and `Tx::set_font_smoothing` on change: Grayscale is Rune's `WindfoilChromium`, Subpixel `WindfoilRgb` (per subpixel where the GPU blends that way, grayscale elsewhere). Rune has no text without antialiasing, so None is `Hinted`, the crispest mode (whole-pixel pens, light autohint) |
| Reduced motion, Sync with the desktop (`reduce_motion`, `sync_reduced_motion`) | `Window::motion_reduced`: the person's choice, or the desktop's while synced. Held on Rune's own transitions (`Cx::reduced_motion`) and on animated pictures |
| When animated pictures play (`animate`) | Never and On hover (Rune's pictures can't play under the pointer alone yet) and reduced motion hold the first frame (`Tx::set_animated_images_paused`, and `pictures::tick`); While Yapfast is focused holds them as the window loses the focus |
| Let others see when you're typing (`share_typing`) | `Client::share_typing`: the core's typing command isn't sent to the backend while off |
| Transparency (`see_through`) | `Prefs::refresh` reads it again on a change, so the window turns transparent, and the desktop blurs behind it, at once (`Tx::set_window_transparent`, `set_window_backdrop`), and at start in `WindowOptions`. It stays solid where the CPU draws or the desktop has no protocol |
| App icon (`application_icon`) | `rune::set_app_icon` on change, which Rune puts on windows opened after it (a window closed into the tray comes back with it) |
| Tray icon (`tray_icon`, `tray_uses_application_icon`) | `Tray::set_icon` on change, with the unread dot kept |
| Scroll speed (`scroll_speed`) | `App::wheel_line` at start, from Rune's 120 points a notch on Linux (40 elsewhere; Windows asks the system, which isn't known here, so a speed other than 100% there starts from 40). Rune has no way to change it while running, so a new speed shows from the next start |

Saved by Settings and not read by the Rune window yet, with why:

- Title bar (`system_title_bar`, `discord_bar`): Rune makes its window with
  the desktop's frame, and decorations are fixed when the window is made
  (`WindowOptions::borderless`, `App::titlebar`); there's no `Tx` to change
  them while it runs, and the bar Yapfast draws (Back and Forward, Inbox and
  Help, the window's buttons) isn't ported. Until it is, the Rune window
  always has the desktop's title bar.
- Which pictures animate (`animate_gifs`, `animate_stickers`,
  `animate_emoji`, `animate_other_images`): `pictures.rs` doesn't know a
  picture's kind.
- Compact display's avatars (`display_compact_avatars`), long messages
  folded (`collapse_long`), reaction counts as digits (`reaction_digits`),
  Discord's boost gems (`boost_gems`), peeking at channels
  (`peek_channels`), the DM search in the switcher (`dm_search_switcher`),
  seconds on the clock (`clock_seconds`), the 12 or 24 hour clock and the
  date's order (`twelve_hour_clock`, `date_format`: the core words a time
  before the window sees it), readable text and text glow
  (`readable_text`, `text_glow`), animated theme changes
  (`theme_transitions`), a theme's performance (`theme_performance`),
  submenus beside or folded (`submenus_beside`, `submenus_slide`), the boost
  goal and plain folder icons (`boost_goal`, `plain_folder_icons`), the
  other people's profile cosmetics (`profile_effects`,
  `decorations`, `nameplates`, `moving_cosmetics`, `name_styles`,
  `name_colours`, `server_tags`, `profile_frames`, `badges`,
  `profile_backgrounds`, `card_connections`) and the taskbar's flash on
  Windows (`flash_taskbar`): each belongs to a feature the Rune view
  doesn't have yet, and its row on Settings only keeps the choice.

## What it does so far

- Sign-in: linking Discord by QR code (drawn from the core's address once
  per code), a pasted token behind "Use a token", the keyring question,
  the captcha, and the local preview. With the `matrix` feature the form is
  Matrix's (homeserver, Matrix ID, password), with the device-verify banner
  above a conversation until the device is trusted.
- The rail & navigation: Direct Messages, servers with mention badges and
  icons/initials, **Add Server** (`+`) and **Discover** (`🧭`) buttons,
  Quick Switcher (`Ctrl+K`), and `Alt+Left` / `Alt+Right` navigation
  history.
- The sidebar: server header menu (Invite People, Create Channel, Browse
  Channels, Leave Server), collapsible categories and channels, **Browse
  Channels**, **Friends** and **Requests** screens, **New DM** modal,
  unread/mention marks, DM avatars, voice dock, and the account bar with
  status/custom status popover.
- The sidebar's server extras (`area/server_admin.rs`, `sidebar_rows.rs`,
  `view/sidebar_top.rs`, `view/boosts.rs`): a server's pinned channels, its
  Voice and Text headings where its network has no categories, the voice
  channels this account doesn't follow under ACTIVE NOW (Show All / Hide
  Voice Channels), the boost goal, the Events and Server Boosts rows with
  the boosts dialog, the DM filter, the empty-list notes, and Wave,
  OFFICIAL and Create invite on rows. The member list's Activity panel is
  `view/activity.rs`; the MFA prompt keeps Discord's ten-second wait before
  a backup code (`mfa_left`).
- The conversation: header (buttons named and worded as Discord's: voice
  chat toggle, Start/Join Voice Call, Start Video Call, Threads, the
  notification bell with its mute and levels, Pinned messages, Add friends
  to the DM or group, member list with its count, profile, Search in the
  server or room, Inbox, Help; a group's name opens Edit Group); global status
  banners (Discord stopped /
  relink, dismissible notices, voice errors); grouped messages, replies,
  reactions, "(edited)", author avatars, inline attachment previews,
  image viewer lightbox, polls (voting + ending confirmation + poll
  creator modal), forwarding modal, pins & search side panels, detached
  timeline Jump-to-Present bar, typing indicators, mention autocomplete
  (`@`/`#`), composer quick tools (`+`), and per-room drafts.
- Around the messages: the unread banner (Mark as read, jump to first), the
  NEW marker, Earlier/Newer messages edges and the welcome blocks of a
  channel or DM; a right-click menu on a message (and, on a picture or
  video, Copy Image/Save/Copy Link/Open Link) with Del and letter
  shortcuts; who reacted in a reaction chip's tooltip and in the Reactions
  window; invite and thread cards; delivery states (Sending, Not sent with
  Retry/Cancel), ephemeral and forwarded lines, and the emoji picker's
  targets (composer, a reaction, a status).
- Message bodies, embeds & bot components: shared Markdown parser with
  headings, quotes, lists, inline styles, fenced code, coloured mentions,
  spoilers, blocked/ignored reveals, link confirmation, and interactive bot
  message component cards (buttons, select menus, and `INTERACTION_MODAL`
  forms).
- Threads & Forums: message thread cards, thread list panel, right-hand
  Aside thread panel with synced draft/reply, the New Thread form (name,
  private switch, first message, the leave question), and the Forum channel
  view with its Sort & View menu, tag filters, list or gallery cards, the
  New Post form with tags and guidelines, and the post bar.
- Voice & Calls: the dock, the stage, its controls, the popups that open from
  them, a DM's call over its messages, the incoming call card and the voice
  channel switch modal. `docs/client/calls.md` has the Rune section.
- Server lifecycle & Discovery: Create Server, Join Server (with invite
  lookup & preview), Invite People, Leave Server/Group, Channel create /
  duplicate / delete modals, Server Discovery search/categories, Browse
  Channels, and Onboarding / Rules Screening.
- Server Settings (server header menu → Server Settings, for an account
  that may change something): the pages this account may open, under
  Discord's groups, with Delete Server for its owner; Server Profile (name,
  icon through the system's file dialog, description), Engagement, Boost
  Perks (banner and invite background), Members (search, order, pages,
  each row's moderation), Invites with Security Actions, Safety Setup,
  Audit Log and Bans; Discord's unsaved-changes bar, reddening when
  leaving was refused; Delete Server and Transfer Ownership dialogs. The
  core holds every page (`ServerSettings`); the window keeps only the
  fields being typed and the open dropdown, and lets go of them as the
  settings close. Roles, Emoji, Stickers, Soundboard, Integrations and
  Server Template say to change them in the iced window for now.
- The person dialog (`AppState::person_dialog`): notes, nicknames,
  unfriending, blocking, and a member's Timeout (with its length), Kick and
  Ban (with how much of their messages go), each with the reason for the
  audit log. A member's menu, in the member list or on Members, offers the
  moderation the core lists for this account.
- People, Inbox, Settings & Security: virtualized member list, profile
  cards (bio, roles, badges, connections, mutuals, notes, block/friend
  actions), Friends & Requests screens, Inbox panel (Unreads & Recent
  Mentions with filters), MFA verification prompt modal, and Settings
  modal (`Ctrl+,`) persisting theme & layout preferences to `layout.json`.
- The desktop: the tray icon with its dot for unread mentions and direct
  messages, and its menu (Open Yapfast, Restart, Quit; Disconnect during a
  call); closing into it; notifications, which open their conversation;
  Yapfast's sounds; a later start bringing the window forward with the
  Discord link it was given; the Linux launcher's unread count; copying a
  picture. Settings has Notifications (on, and whether they say what
  messages say) and Window (starting at sign-in and minimized, Close to
  tray); Advanced has Discord's links, the log level and the log. Push to
  talk (Voice: on or off, its keys and release delay) and Keybinds (add
  one, choose its action, record its keys, turn it off, remove it, and the
  window's own shortcuts as the shared keymap lists them); toggling keybinds mute, deafen and switch push to talk.
  About: the build (Copy version), what the last look at the releases
  found, an update's progress, the release's notes, Update and restart,
  View release, Skip this version, Check now, Check for updates and
  nightlies, and Yapfast's links.
- Your account: the footer card opens the account popover (status, custom
  status dialog, Switch Accounts, Copy User ID, User Settings), Manage
  Accounts, and the mic and headphone carets open a device menu
  (`view/status/`, `accounts.rs`, `device_menu.rs`). Settings → My Account
  shows the username dialog and sign-out; Connected Apps links services,
  turns their profile and status display on, and deauthorizes apps after
  asking; Profiles (and Edit Profile on the popover) is the profile editor
  in `view/profile_editor/`: the card with its styles column, the Server Tag
  picker, unsaved-changes bar, Settings' tabs and per-server profiles, and the
  Display Name Style window (`view/name_style.rs`). Pictures come from the
  system file dialog through the pump (`Inbound::ProfilePicked`). The editor
  takes a hex code for the banner and name colours where iced has a colour
  pad.
- The full profile (`view/profile_full.rs`, from View Full Profile or a
  mutual count on the card): the card down its left, and Board, Activity,
  Wishlist and the mutual friends and servers as tabs, each asking Discord
  once when it opens and showing Discord's words while it's empty
  (`profile_tabs.rs` draws what the tabs and the editor's share,
  `profile_look.rs` works out the tabs, counts and offers). The card also
  says Friends Since, Member since for a connection, the call someone is in
  and its Join, and keeps Copy User ID under More actions.

The fake Discord server with `--extra 100 --images 3` supplies an image
for every third extra message in the general channel.

![Markdown and inline previews in the Rune timeline](../images/rune-attachments.webp)

POST to the fake’s `/_control/embeds` endpoint to see article previews and
the status bot’s card with a thumbnail, code and inline fields.

![The status bot’s card in Rune](../images/rune-embeds.webp)

## Compact layout

In a window narrower than 700 points (`window::mobile::BREAKPOINT`), and on
Android and iOS at any width, the window draws one page at a time instead of
the rail, the sidebar, the conversation and a panel side by side. One
function, `window::mobile::is_compact`, decides; `view::mobile::note` records
the window's width and safe area (and the keyboard's inset) once per view for
the handlers that run between views, so `Window::compact()` and
`Window::side(wide)` agree with what was drawn. The window's smallest size is
360×480, so a desktop window can be dragged narrow enough to see it.

The pages, from the bottom:

- **Home** (`Pane::Home`, where a phone starts): the rail and the channel
  list side by side, the list taking the width the rail leaves
  (`Window::sidebar_width`).
- **Conversation** (`Pane::Conversation`): the open room, or the Friends,
  Browse Channels, Discover or onboarding screen that takes its place. Its
  header is `view::mobile::header`: Back, the name and a More button. More
  opens a bottom sheet holding the desktop header's own buttons (Threads,
  Pins, Members, Search, Inbox, Call), so each keeps its own conditions and
  press; the sheet closes once what it opened shows, on its scrim and on
  Back.
- **A panel** (Inbox, a profile, Pins, Search, a thread, the thread list, a
  new thread, the members) is a layer over the conversation that the core and
  `roster.open` already keep. In the compact layout it takes the whole page,
  in place of the conversation (`mobile::panel_open`, `Window::side` for its
  width). A panel added to the workspace in `view::view` is added to
  `panel_open` too. Each panel's own titled header
  starts with Back (`.children(w.back_lead())`, nothing on the desktop); a new
  panel header does the same.
- **A dialog** shows as a card over the page on the desktop and as a page
  when its card comes from `kit::modal_card`: the window under the safe area.
  Dialogs with a fixed size use `kit::modal_card` (the new-DM, poll, select,
  bot-form and add-people dialogs); the others are cards narrowed to the window
  (`Window::card_width` and `card_height`): the picker, reactions, the
  switcher, Forward, MFA, the person dialog, and the server and channel
  settings' dialogs. A new dialog uses one or the other.
- **Settings, Server Settings and Channel Settings** are two pages under a Back
  bar (`view::mobile::sections`): the list of sections, then the chosen
  section's page. A section row sets `mobile.detail` (`show_section` for
  Settings), and Back returns to the list through each screen's own Escape
  (`mobile_detail_back`), then closes the screen. Keybinds and Window are not
  listed on a phone. A server's unsaved changes stay in its draft while its
  list shows, and leaving still nudges the bar once the list is left.
- **A menu** (`view/menu`) is a sheet from the bottom with the rows across the
  window, 44 points high; a row's submenu replaces the rows under a Back row,
  opened by a press and not by hovering, and Back (Escape) leaves it before it
  closes the menu. The other popovers (the account card, the server menu, the
  header's bell, the call popups, the info cards) still open beside what they
  are anchored to.

`view::view` builds the same workspace in both layouts and asks
`view::mobile` at each piece (`home`, `skip_main`, `frame`), so a feature
ported to the desktop layout is on the phone. The page stack is the window's,
not the core's: `AppState.selected` stays, so drafts, history and unread
marks keep working. Actions that open a conversation or a screen beside it
push Conversation (`Window::mobile_enter`, in `dispatch`); a wide window keeps
Conversation, so narrowing it keeps what is open.

**Back is Escape.** The Back button, the Back key and Android's Back (which
Rune sends as `Key::Escape`, through `App::on_key`) all run
`Window::escape`, which closes the topmost of the dialogs, menus, panels and
composer states and, last, steps the stack out of the members page, the
sheet and Conversation (`mobile_escape`). On Home it closes nothing, and
Android leaves the app. `App::on_back_gesture` is set to a handler that
declines: Android hands the system's Back to Rune only when the window has a
handler, and a declined gesture falls back to Escape.

Tests are in `src/tests/mobile_*.rs`, at 390×844. Screenshots at that size:
`YAPFAST_UI=rune YAPFAST_RUNE_ARGS="--snap shot.png --settle --size 390x844"
./target/fast/yapfast --preview`.

## Still to port

Most of the desktop client is now ported to `yapfast-rune` (animated GIF/APNG/WebP/Lottie
pictures with reduced motion, group DM composite icons, custom emoji bitmaps,
uploads/drag-and-drop/clipboard paste, attachment downloads, full expression picker,
slash command builder, voice/video playback with volume and fullscreen overlay,
video calls/camera preview/screen share/device selection, Server Settings' Roles, Emoji,
Stickers, Soundboard, Integrations and Server Template pages, channel permission
overrides, Sounds/custom sound sets/Streamer Mode, cross-platform `rune-shell` taskbar
badge, `Tx::open_url`, `rune::login_item`, `rune::set_app_icon`, `App::windowless()`
tray start, `rune::power::system_idle_time()` away detection, and
`YAPFAST_UI_TEST_CONTROL` for `scripts/ui-session`).

Remaining areas before making Rune the default desktop window:

1. Keybinds' mouse buttons (Windows).
   Left to the iced window, which Rune can't draw or hear: a theme package's art, fonts,
   sounds and motion, an unidentified key in a keybind ("Unknown key"; Rune hears
   identified keys only), font smoothing's restart note (Rune's smoothing is its own
   pipeline, switched live), the GPU-failure banner (Rune opens on the CPU painter and
   hands over to the GPU, with no failure to report) and the Debug-only sign-in labels.
2. Plugin screens, slots, overlays, notifications, and keybinds (`yapfast-plugin-host`).
3. Final cutover: make Rune the default window, remove `yapfast-iced`,
   `yapfast-iced-kit`, and the iced patches under `vendor/`, and replace any
   remaining bespoke `src/` desktop glue beyond `rune-shell` with crates.io packages.
   Delete at the cutover, with their iced-only users: `src/instance.rs` and
   `src/protocol.rs` (see [Single instance and links](#single-instance-and-links-rune)).

## Single instance and links (Rune)

With `YAPFAST_UI=rune` the data folder's one Yapfast is Rune's
`single_instance`, not `src/instance.rs`. `main` asks first
(`claim::claim`, which calls `yapfast_rune::claim_instance`), before the
background runtime or any window, and ends when another Yapfast already
runs there:

- The name is the app id for the usual data folder (so a `DBusActivatable`
  desktop entry reaches it) and the id plus `.d` and a hash of the folder
  for another, so each folder is its own and `--data-dir` always starts.
  Settings → Window → "Allow multiple windows" skips the claim; the preview
  never makes one.
- Linux: the first process binds `$XDG_RUNTIME_DIR/rune-instance-<id>.sock`
  and serves `org.freedesktop.Application` on the session bus; a later
  start sends its arguments and activation token (`XDG_ACTIVATION_TOKEN`,
  `DESKTOP_STARTUP_ID`) and ends. The token goes to the window that opens
  or comes forward (`AppHandle::open`), as `src/instance.rs` passed it to
  `xdg_activation_v1`. Windows: a named pipe, and the first process lets
  the later one take the foreground.
- `rune::url_schemes(["yapfast", "discord"])` names what counts as a link,
  so a flag's URL isn't one. Rune delivers those to `on_open_url`
  (`links.rs`), which sets the link to open once Discord is online and
  brings the window forward. A start's other arguments reach
  `on_open_args`, which finds the web links the schemes leave out
  (`https://discord.com/channels/…`) and keeps `--background` from
  raising anything: a later `--background` without a link does nothing,
  as before. `on_reopen` opens a window closed into the tray when the
  system asks to reopen (D-Bus `Activate`, the Dock). `on_open_files` is
  unset: the system opening a file isn't something Yapfast does.
- Before Yapfast starts itself again (Restart, an update) it calls
  `rune::release_instance()`, so the next start claims the folder at once;
  on Windows the replacement starts before this process exits.

Settings → Window → "Open Discord links in Yapfast" claims `discord:` and
`yapfast:` through `AppHandle::claim_url_scheme`, and gives each previous
handler back with `restore_url_scheme` when turned off. The tokens Rune
returns wait in `url-scheme-previous` in the data folder. A claim the iced
window made kept nothing of Rune's, so turning that off from the Rune window
goes through the root crate's `protocol` module.

Still the root crate's, to delete at the cutover with `src/instance.rs`
and `src/protocol.rs`: the iced window's single instance, `--open-link` and
its Windows quoting (`main.rs`, which both windows share), and
`protocol::refresh` at start (Windows only).

To try it under `scripts/ui-session`: start it with `--discord` (the preview
never claims the folder) and `YAPFAST_UI=rune`, then `do 'again LINK'` starts a
second Yapfast on the same folder and says how it ended: exit 0, the link open
in the first, which keeps its window closed for `again --background`.

Audio needs no cutover step: `audio_io` is in `yapfast-core`, shared by both windows, and
uses cpal, libpulse or WASAPI by platform (see [Sound backends](../voice.md#sound-backends)).

