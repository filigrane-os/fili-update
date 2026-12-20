# Arrivage (`fili-update`)

Arrivage shows the pending updates of this machine by source (xbps packages, restricted packages, the Filigrane clone, AI agents) and installs them all.
- Read with the command line, not with the window: `fili-update check --json` (add `--refresh` to read the repositories again) and `fili-update status --json` (last update, snapshot taken before it, restart pending).
- Installing changes the system: `fili-update apply` and the `update` action only after the user explicitly agreed, in this conversation. Say first what would be installed and whether a restart will follow. The password is asked by the system; never try to supply it.
- Never restart the computer yourself, and never interrupt a running installation.
- `fili-update ctl [--pid PID] action NAME` drives the open window (refresh, next, previous, release-notes, toggle-details): the same actions as its menu. `update` only opens the confirmation dialog for the user.
- Channels (`docs/channels.md`): `fili-update channel get --json` reads the channel (stable, test, dev) and the branch of the Filigrane clone. `fili-update channel set NAME` changes what the machine receives: only when the user asked for it; the system asks the administrator password. Recommend stable unless the user wants to test.
- Automatic updates (`docs/automatic-updates.md`): `fili-update auto status --json` reads them. `fili-update auto on` installs updates without asking from then on: only on the user's explicit request, never on your own initiative (the system asks the administrator password). `fili-update auto off` and `fili-update auto set KEY VALUE` (frequency daily|weekly, idle, on_battery, notify true|false) change them. `fili-update auto tick --dry-run` says whether one would run now, without installing anything.
- After a failure, `fili-update status --json` and the window's details say what happened; a snapshot number is the way back (`snapper -c root`), which the user decides.
