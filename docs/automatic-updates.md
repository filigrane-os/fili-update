# Automatic updates

Off by default. Once the user turns them on, Arrivage installs the package updates without asking, when they are due,
on mains power and (by default) while the session is idle, then says what it installed in a notification. It never
restarts the computer.

    fili-update auto                      on or off, the frequency, the last try
    fili-update auto status --json        {on, enabled, consented, frequency, idle, on_battery, notify, last}
    fili-update auto on                   asks the administrator's password once, then on
    fili-update auto off                  off at once (the password, if given, also takes the polkit rule away)
    fili-update auto set frequency weekly     daily (default) | weekly
    fili-update auto set idle false           only while the session is idle (default true)
    fili-update auto set on_battery true      also on battery (default false)
    fili-update auto set notify false         a notification after each run (default true)
    fili-update auto tick [--idle] [--dry-run]

In the window: Settings (Ctrl+,) > Automatic Updates, or the menu Updates > Automatic Updates….

## Consent

Filigrane asks before every system upgrade. Automatic updates are the user's standing consent, given once and on
purpose:

1. `fili-update auto on` runs `pkexec fili-update-helper auto-consent on`: an administrator types the password.
2. The helper (root) adds `uid login` to `/var/lib/fili-update/auto-consent` (readable by all) and writes
   `/etc/polkit-1/rules.d/50-fili-update-auto.rules`, which lets the action `org.filigrane.update.auto` through without a
   password for these users only, from a local session.
3. That action only covers `fili-update-helper auto-upgrade` (polkit annotation `exec.argv1`): the same upgrade as the
   window (snapper snapshot before and after when configured, `xbps-install -Syu`, xbps first when it is outdated),
   which refuses to run when the caller is not in the consent file. Every other verb of the helper still asks.
4. `fili-update auto off` writes `enabled = false` in `~/.config/filigrane/fili-update.toml` first, which is enough to
   stop everything; then the helper removes the user from the consent file and rewrites (or removes) the rule.

`fili-update auto tick` never calls pkexec without the consent file naming the user: a missing consent can never end in
a password window popping up on its own.

## When

`fili-update auto tick` decides, in this order, and returns at once when a condition fails:

1. `[auto] enabled` is not `false` in `fili-update.toml`, and the consent file names the user;
2. due: one day (minus 4 hours, so the hourly tick does not drift) or one week since the last successful try, 6 hours
   after a failed one;
3. on mains power, or a machine without its own battery (a mouse's battery does not count), unless `on_battery = true`;
4. idle: the tick was given `--idle`, unless `idle = false`.

Two things start it, and neither stays in memory:

- **swayidle** (distribution side, `bar-toggle idle`): `timeout 900 'fili-update auto tick --idle'` while on mains power;
  after 15 minutes without input, the tick runs once.
- **the bar module** of Arrivage: `fili-update auto tick` every hour, without `--idle`, which only counts when
  `idle = false`.

A lock (`~/.local/state/filigrane/fili-update/auto.lock`) keeps two ticks from meeting; the xbps lock keeps a tick and
the window apart.

## What it installs

Only the packages (Void and Filigrane): the restricted packages are built on the machine, the distribution's clone
needs `bootstrap.sh` and the AI agents have their own program; they stay in the window. A failure writes the usual
incident (`fili-incident`) and the reason in the notification; the next try waits 6 hours.

After each run: `~/.local/state/filigrane/fili-update/auto.json` (`tried`, `ok`, `updated`, `reboot`, `failed`), a
notification (`notify-send -a Arrivage`: "N updates installed", the first five names, "Restart the computer when
convenient to finish." when a kernel, glibc or niri changed), and the bar counts again. The usual `last.json` of
`fili-update status` is written too, so the restart band of the window and the snapshot number are the same as after
a manual update.

## Testing

Nothing in the tests installs anything: `tests/helper.sh` runs the helper and `fili-update auto tick` against fake
`xbps-install`, `snapper`, `pkexec` and `notify-send`, with the consent file, the channel file, the power supplies
(`FILI_UPDATE_POWER`) and the settings in a temporary directory. `fili-update auto tick --dry-run` on a real machine
says whether a run would start now and how many updates it would install, without installing (it still reads the
repositories, like `check --refresh`).
