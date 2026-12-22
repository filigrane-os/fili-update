# Arrivage (fili-update)

The updates of [Filigrane](https://github.com/filigrane-os/filigrane): Void and Filigrane packages, restricted
packages, the distribution itself and the AI agents, in one list.

`fili-update` (or `arrivage`) opens the window: the pending updates by source, "Update All" (after a confirmation),
the progress, the output of the installation (Ctrl+L), and what is left to do afterwards (restart, `bootstrap.sh`).
A running installation cannot be closed. `make dev run` builds and opens it from the sources.

The same from a terminal:

    fili-update check             from what is already known on this machine (the package indexes of the last sync)
    fili-update check --refresh   asks the network, without root and without writing the system indexes
    fili-update check --json      for programs
    fili-update apply             shows the list, asks, then installs (`--yes`: without asking)
    fili-update status            the last update: snapshot, failure, restart needed
    fili-update channel [set NAME]  the update channel: stable (default), test or dev (docs/channels.md)
    fili-update auto [on|off]     automatic updates, off by default (docs/automatic-updates.md)

`apply` upgrades the packages through `fili-update-helper`, the only part run as root (`pkexec`, administrator
password), with a snapper snapshot before and after when `/` has a snapper configuration. The password window, the
helper and the polkit policy need `sudo make install` (`PREFIX=/usr` in a package).

`FILIGRANE_DIR` names the clone of the distribution; without it, it is found from `~/.local/bin/fili-restricted`.

## Weight

Measured on each release, the window open and idle (resident memory, CPU averaged over 10 s).

| Version | Window RAM (RSS) | CPU idle |
|---|---|---|
| 0.3.1 | 150 MiB (PSS 69 MiB, private 39 MiB; 2026-12-22, kit fili-ui 0.42.1) | 0.1 % |
| 0.3.0 | 149 MiB (PSS 67 MiB, private 37 MiB; 2026-12-22) | 0.1 % |
| 0.2.0 | 149 MB | 0.1 % |
