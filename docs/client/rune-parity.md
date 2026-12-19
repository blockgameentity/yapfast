# Rune window parity with iced

What the iced window (`crates/yapfast-iced`) does that the Rune window
(`crates/yapfast-rune`) must do before the cutover deletes iced. The string
measure (every iced UI string used by Rune) is complete, but a feature with no
new text isn't caught by it, so this list walks the docs under `docs/client/`
and iced's module tree instead. A row is **done** (Rune does it), **partial**,
**missing**, or **impossible** (Rune has no API for it, named). Each row was
found by reading the iced module and looking for its state, its core `Action`
or its pref in the Rune crate. A row that a later commit closes changes its
status in that commit.

Rune's pinned source is the checkout of rev `158edb0`. Two of the old notes in
[rune.md](rune.md) were wrong about it: Rune **can** draw the app's own title
bar (`App::titlebar(Titlebar::new(height))`, the band marked `.window_drag()`,
the caption buttons drawn by Rune, `Cx::chrome_insets`) and **can** open more
windows (`Tx::open_shared_window`, `AppHandle::open_shared_window`).

## Rail and sidebar

| Feature | iced | Rune | Notes |
|---|---|---|---|
| Server folders: tile with a preview, open and close, nested servers, the folder's mentions and unread dot, `Action::OpenFolders`, the folder's name tooltip and menu | `rail.rs` (`Kind::Folder`, `Kind::Nested`, `Event::Folder`) | done | `rail.rs`, `view/rail/`; Close all folders keeps what it closes |
| Unread DMs on the rail above a divider, DM home's unread dot and badge with friend requests | `rail.rs` (`Kind::Dm`, `home`) | done | `rail.rs` |
| Favorites tile | `rail.rs` (`@favorites`) | done | |
| Pill: tall while open, a dot while unread, half under the pointer | `rail.rs` | done | the tile is a `hover_group`, so its half-tall pill (`pill-pointed`) and its dot (`pill-dot`) swap on `group_opacity` with no state of ours |
| Speaker on a server with people in voice (green in a call) and the busy channels in its tooltip | `rail.rs` (`Media`, `Busy`) | partial | the speaker; not the tooltip's list of who is where |
| Server badge counts as Discord counts them (muted, unlisted, voice chats) | `rail.rs` (`marks`) | done | `rail.rs` ports iced's marks |
| Middle click marks a server or folder read | `rail.rs` (`Event::MarkRead`) | done | |
| Drag a server or folder to reorder it, or onto a folder (`Action::FileServer`) | `rail.rs` (`Drag`, `Destination`) | done | Rune's payload drag, `view/rail/drag.rs` |
| Plain folder icons (`plain_folder_icons`) | `rail.rs` | done | read from `layout.json`; boost goal is `view/sidebar_top.rs` |
| Plugin buttons at the rail's foot (`ui.rail`) | `rail.rs` | done | see Plugins |
| Rail resizing by a theme, text rail, a theme's tiles, ground and foot art | `rail.rs` (`RailTiles`), `theme_art.rs` | missing | theme packages: below |
| Plugin column in the rail (`plugin_column`) | `plugin_column.rs` | missing | |
| Channel and category drag in the sidebar (`Action::MoveChannel`, the permissions question) | `arrange.rs` | done | `view/arrange.rs`: payload drag from a row, `lists::Places`, dimmed rows, a drop line; Rune scrolls the list at its ends and cancels on Escape. Empty categories list no heading in Rune's sidebar, so they take no drop |
| A person in a voice channel dragged onto another channel (Move to) | `arrange.rs` | impossible | Rune's sidebar lists no people under a voice channel: they show on a card that takes no pointer and goes when the pointer leaves the row, so there is nothing to pick up. It would need people rows under each voice channel in the virtual list (a sidebar redesign), or a card that keeps the pointer; the Move to menu row does the same |
| Row drag onto the conversation's right half (a plugin's `row_drags`) | `row_drag.rs` | missing | needs a split view Rune doesn't have |
| Peek at a channel with Alt held (`peek_channels`, `AppState::peek`) | `peek.rs` | done | `view/peek.rs`: `App::on_modifiers` hears Alt alone, a sidebar row's hover and first pointer move say which row and where, and the core's `Action::Peek` is asked 120 ms after the pointer settles; the cards sit beside the sidebar and take no clicks |
| Folding panes by a plugin (`ui.fold_panes`) | `pane_fold.rs` | missing | |
| Tree sidebar of a theme | `sidebar/tree.rs` | missing | theme package feature |
| Channel list: categories, unread marks, pinned, voice, boosts, DM filter | `sidebar/*` | done | `area/server_admin.rs`, `sidebar_rows.rs` |

## The window's own frame

| Feature | iced | Rune | Notes |
|---|---|---|---|
| Yapfast's title bar: Back and Forward, Inbox, Help, minimize, maximize, close, a drag to move, a double click to maximize | `window_bar.rs`, `frame.rs` | done | `titlebar.rs` (policy), `view/title_bar.rs` (band), `App::titlebar(.own_frame(true))` at start; Rune draws the caption buttons, move and maximize by `.window_drag()`. Rune draws the resize edges too. The arrows and tools are text faces with a help string, not iced's glyphs and tips |
| Title bar setting (`system_title_bar`, `discord_bar`), applying from the next start | `frame.rs` | done | the frame at the next start, `discord_bar` at once (`Cx::titlebar_height`); the Inbox and Help move between the bar and the header |
| Window zoom (Ctrl+`=`, Ctrl+`-`, Ctrl+0) | `shell.rs` | missing | |
| A call tile popped out (Pop Out Stream, Video, User) with Stay On Top and Return | `call/popout.rs` | done | `view/call/popout_window.rs`: `Tx::open_shared_window` with a `SharedWindowSpec` whose view fn reads the same `Window` (the host shares the state itself, so `Window` needed no change); the window's key says which tile it shows, Stay On Top is `WindowHandle::set_always_on_top`, `on_close` returns the tile, and the call ending closes it. Not seen in a headless test (no secondary windows there): the state and the key are tested, the window by `scripts/ui-session` |
| Several Yapfast windows (`multiple_windows`) | `instance.rs` | done | Rune's `single_instance` skip |
| Placement kept across starts | `shell.rs` | impossible | Rune restores a frame on macOS only (`remember_frame`) |
| Flash the taskbar on Windows (`flash_taskbar`) | `shell.rs` | impossible | no `Tx` call flashes the taskbar |
| GPU-failure banner | `graphics.rs` | impossible | Rune opens on the CPU painter and hands over, with no failure to report |
| Blur behind a see-through window on X11 | `src/blur.rs` | impossible | `_KDE_NET_WM_BLUR_BEHIND_REGION` isn't one of `WindowBackdrop`'s |
| Closing into the tray, tray menu, notifications, sounds, single instance, links, autostart, updates, away | `shell.rs`, `desktop.rs` | done | see [rune.md](rune.md) |

## Keyboard

| Feature | iced | Rune | Notes |
|---|---|---|---|
| The keymap file's shortcuts: Help, Mute, Deafen, Pins, Inbox, Mark top inbox, Members, Emoji, Stickers, Upload, Copy link, Join server, Current call, Answer, Start call, Previous and Next server | `shortcuts.rs` | done | `shortcuts.rs`, heard before the focus does; a custom keybind on the same chord takes priority |
| Page Up and Down scroll the list opened last by 0.9 of its height, Shift+Page Up to the first unread, Shift+Page Down | `paging.rs` | partial | Rune's own Page Up and Down scroll the nearest list; Shift+Page Up jumps to the first unread; Escape's last step isn't ported |
| The keyboard through the messages (Alt+Up from the composer, arrows, Home/End, letter keys) | `timeline/keys.rs` | done | `view/message_keys.rs`: the composer's `on_input_key` takes Alt+Up (and blurs); while a message is stepped on the window's `on_key` gets the arrows, Page keys (a list's visible rows), Home, End, Enter, the Menu key, Shift+F10, Alt+Enter, Escape and the menu's own letters (`message_key_act`), and `scroll_into_view_in("timeline", item)` shows the row; the row is lit with its `⋯` bar and a 3 px edge, and a press outside the timeline (`on_any_press`) takes the keys back |
| A configured keybind has priority over the built-in with the same chord | `shortcuts.rs` (`custom_owns`) | done | `keybinds/heard.rs`'s `custom_owns`, as iced's: only once the desktop runs the keybind (not while it is still being asked), by scan code and modifiers |
| An unidentified key in a keybind, mouse buttons in a keybind | `keybinds.rs` | impossible | Rune hears identified keys, and no mouse button, in its key hooks |

## Messages, people and settings the window reads

| Feature | iced | Rune | Notes |
|---|---|---|---|
| Messages, groups, replies, reactions, attachments, embeds, polls, components, forwards, threads, forums, editing in the row, text selection | `message/*`, `timeline/*`, `edit.rs` | done | |
| Long messages folded (`collapse_long`) | `message/mod.rs` | done | `view/fold.rs` |
| Compact display's avatars (`display_compact_avatars`) | `message/compact.rs` | done | `view/timeline.rs`'s `author_face`, at the text's size before the name; Rune's Compact is the name line and the text, with no time column, as before |
| Reaction counts as digits (`reaction_digits`) | `menus.rs` | done | `view/message_quick.rs`: the message menu's four quick reactions (the account's frecency, `frequent_reactions_in`), numbered in their corners with the setting, and 1 to 4 react from the menu |
| Seconds on the clock (`clock_seconds`), the 12 or 24 hour clock (Auto reads the system's), and the times moving on as they turn | `timeline/clocks.rs`, `system_clock.rs` | done | message times follow the clock and seconds (`view/times.rs`, `system_clock.rs` ported as it was); while a timeline shows, ONE wake to the next local midnight (`Window::sync_day`) rebuilds it, so "Yesterday at" and the dates move on; a message's time reads the minute only through its day, and the call, poll and activity clocks keep their own timers |
| Picture viewer's Zoom In and Out, drag, wheel, click to zoom about a point | `media_zoom.rs`, `image_viewer.rs` | done | `view/viewer_zoom.rs`: the bar's toggle, a click about the point (a click without a drag fits it back), a drag or the wheel while zoomed, held over the room, fitted again on stepping; `El::scale` and `El::offset` in a clipped room, which Rune springs and lands at once under Reduce Motion |
| Which pictures animate: GIFs, stickers, emoji, other (`animate_*`) | `pictures.rs`, `playback.rs` | done | `pictures::Kind`: attachments are GIFs (stickers when placed as one), custom emoji and the emoji picker are emoji, the sticker picker stickers, the GIF picker GIFs, the rest other; `set_playing` reads the four flags once per prefs change, and a held kind keeps its first frame and starts no decoder |
| Boost gems on members (`boost_gems`) | `members.rs` | done | a gem after the name, with "Server boosting since" as its tip; without the setting, no gem and no tip |
| Cosmetics of others: decorations, nameplates, profile effects, frames, backgrounds, name styles, server tags, connections (`profile_effects`, …) | `looks.rs`, `profile/cosmetic.rs`, `members.rs` | partial | Rune draws badges and name colours |
| Streamer mode's cover (names, tags, links hidden), the pill on the account card, the toast | `privacy.rs`, `privacy_notice.rs` | partial | Rune silences sounds and notifications only |
| The DM search in the switcher (`dm_search_switcher`) | `switcher.rs` | done | `view/sidebar_top.rs`'s `search`: with the setting, the DM list's top is Discord's Find or start a conversation button (opening the quick switcher) in place of the filter field, and the list isn't filtered |
| Search history kept across starts (`layout.json`'s `search_history`) | `search.rs` | done | read at the first frame, written when a search adds to it |
| Search's From filter and member search | `search_filters.rs` | done | iced's From filter suggests from the same `mention_candidates` Rune uses; there is no other member search |
| Drag and drop of files onto the window, the aside's composer and a new thread; the hover highlight | `uploads.rs`, `drop.rs` | done | Rune's `on_drop_files`, `on_drop_hover` |
| Search popout, Filters dialog | `search_popout.rs`, `search_filters.rs` | done | |
| Peeking at channels (`peek_channels`) | `peek.rs` | done | as above |
| Submenus beside or sliding (`submenus_beside`, `submenus_slide`) | `menus.rs` | done | `menu/fold.rs`: with `submenus_beside` off a row's submenu folds down under it, indented 12, a press toggling it and hover not opening it; `submenus_slide` glides the height with `fold_glide` |
| Theme packages: art, fonts, sounds, motion, chrome, text effects, transitions, readable text, text glow (`theme_art.rs`, `theme_chrome.rs`, `theme_effects.rs`, `theme_transition.rs`) | `theme*.rs` | missing | Rune draws a package's colours only; a large port of its own |
| Notification's click when Yapfast isn't running; the tray menu's Open focusing a Wayland window | `notify.rs`, `tray.rs` | impossible | needs `Identity::activation` and the installer; a menu pick has no activation token |
| Font smoothing's restart note | `settings/font.rs` | impossible | Rune switches smoothing live |
| Linux idle on sway, Hyprland, COSMIC and X11 | `idle.rs` | partial | the root crate's helper stays |

## Plugins

| Feature | iced | Rune | Notes |
|---|---|---|---|
| Slots: banner, composer, call actions, voice panel, profile, message, sidebar banner, account, settings page, dialog | `plugin_slots.rs` | done | `plugins/slots.rs` |
| Tree widgets | `plugin_tree.rs` | partial | `plugins/tree.rs` draws the common ones |
| Settings → Plugins, consent, sign-in, safe mode, toasts, web-named keys, overlay | `plugin_*.rs`, `settings/pages/plugins*` | done | |
| Manifest `ui`: hidden parts (`Part`) | `plugins_ui.rs` | partial | `plugins/look.rs` derives `UiOverrides` when the core says the plugins changed (`Effect::Interface`, which the window ignored until now, so no real plugin's name reached the slots either) and hides the rail, channel list, header, account panel, member list, account identity, typing line, welcome, the composer's +, GIF, sticker and emoji buttons, and a message's Reply, React and More. Not drawn: the sidebar banner (Rune draws none), replaced parts |
| Manifest `ui`: colours and sizes | `plugins_ui.rs` (`dressed`, `keep_sizes`) | missing | the colour tokens are iced theme fields; Rune's `Look` has to name each by hand, and the sizes (gaps, row height, widths) are read in many views |
| Manifest `ui`: rows added to menus, rows relabelled, hidden or moved | `plugins_ui.rs`, `menus.rs`, `place_menus.rs`, `person_menu.rs` | partial | done for place menus (server, header, folder, category, channel, thread, DM, group DM) and a person's; missing for the message menu, the composer's and attach menus, a picture's, an emoji's, sticker's and role's, and a profile's overflow (Rune has no such menu yet) |
| Manifest `ui`: buttons in the rail and in a conversation's header | `rail.rs`, `header.rs` | done | a tile of the label's first letter, and a text button; no kit icon (`ui::ICONS`) is drawn, and the tooltip always names the plugin |
| Pane tabs (`plugin_tabs`), the rail column, folding panes, row drags | `plugin_tabs.rs`, `plugin_column.rs`, `pane_fold.rs`, `row_drag.rs` | missing | |
