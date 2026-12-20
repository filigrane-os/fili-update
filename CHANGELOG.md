# Changelog

## Unreleased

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
