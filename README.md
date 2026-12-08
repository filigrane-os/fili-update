# Arrivage (fili-update)

The updates of [Filigrane](https://github.com/filigrane-os/filigrane): Void and Filigrane packages, restricted
packages, the distribution itself and the AI agents, in one list.

Only the command line exists for now:

    fili-update check             from what is already known on this machine (the package indexes of the last sync)
    fili-update check --refresh   asks the network, without root and without writing the system indexes
    fili-update check --json      for programs
    fili-update apply             shows the list, asks, then installs (`--yes`: without asking)
    fili-update status            the last update: snapshot, failure, restart needed

`apply` upgrades the packages through `fili-update-helper`, the only part run as root (`pkexec`, administrator
password), with a snapper snapshot before and after when `/` has a snapper configuration. The password window, the
helper and the polkit policy need `sudo make install` (`PREFIX=/usr` in a package).

`FILIGRANE_DIR` names the clone of the distribution; without it, it is found from `~/.local/bin/fili-restricted`.
