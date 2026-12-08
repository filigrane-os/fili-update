# Arrivage (`fili-update`)

Arrivage shows the pending updates of this machine by source (xbps packages, restricted packages, the Filigrane clone, AI agents) and installs them all.
- Read with the command line, not with the window: `fili-update check --json` (add `--refresh` to read the repositories again) and `fili-update status --json` (last update, snapshot taken before it, restart pending).
- Installing changes the system: `fili-update apply` and the `update` action only after the user explicitly agreed, in this conversation. Say first what would be installed and whether a restart will follow. The password is asked by the system; never try to supply it.
- Never restart the computer yourself, and never interrupt a running installation.
- `fili-update ctl [--pid PID] action NAME` drives the open window (refresh, next, previous, release-notes, toggle-details): the same actions as its menu. `update` only opens the confirmation dialog for the user.
- After a failure, `fili-update status --json` and the window's details say what happened; a snapshot number is the way back (`snapper -c root`), which the user decides.
