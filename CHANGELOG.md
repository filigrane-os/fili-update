# Changelog

## 0.5.1

- Menus: one taller than the window scrolls, a submenu without room beside its menu takes its place with a row to go back,
  and the arrow keys skip separators and unavailable entries in submenus too (fili-ui kit v0.46.0).

## 0.5.0

- After an update of Filigrane, `bootstrap.sh` is only asked for when the changes need it, with the option that covers
  them (`--fili-shell`, `--dotfiles-only`, `--apps`): nothing to run for documentation, tests, or the new version of an
  application that its package already brought.
- The list: applications first, by their name and icon, then the system; the new version stands out from the old one, a
  package that needs a restart says so, each section gives its size.
- While the updates are installed, their progress is under the header, the width of the window; the same place then says
  what is left to do, one line each.

## 0.4.0

- Themes may bring ornaments ([decor] of the theme file, see the noel theme): snow, a frame and figures around the window, in the sidebar, on dialogs and buttons. A window that is already open takes them, and gives them back, when the theme changes. Nothing changes under a theme without them (fili-ui kit v0.43.1).

## 0.3.1

- fili-ui 0.42.1 (from 0.40.0): the kit the other Filigrane applications ship with; nothing in Arrivage changes on screen.

## 0.3.0

- Its pane in Réglages: `shell/settings/updates.toml` (channel, automatic updates), installed in
  `/usr/share/filigrane/shell/settings/`, replaces the Updates section of the shell's own settings page.
- Rust rules: clippy pedantic in `make check`, unsafe code only in `src/sys.rs` and the Qt bridge; the automatic-update
  lock uses `File::try_lock`, the inotify descriptor is owned, the incident log copies only its last 200 lines.

## 0.2.0

- Update channels: `fili-update channel [get|set stable|test|dev]` and Settings > Channel. The channel moves the xbps
  repository of Filigrane (`/etc/xbps.d/05-fili-channel.conf`, written by the helper) and the branch of a clean clone
  of the distribution (main, test, develop). See `docs/channels.md`.
- Automatic updates, off by default: `fili-update auto on|off|set|tick` and Settings > Automatic Updates. Turning them
  on asks the administrator's password once (consent file and polkit rule for the helper's `auto-upgrade` only); they
  run when due, on mains power and while the session is idle, notify what they installed and never restart the
  computer. See `docs/automatic-updates.md`.
- `docs/proposal-store.md`: two options for a store, not implemented.

## 0.1.0

- `fili-update check`: what can be updated.
- `fili-update apply` and `status`.
- The window (Qt Quick, `Fili.UI`), its bar menu and its `ctl` commands.
