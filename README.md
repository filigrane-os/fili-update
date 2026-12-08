# Arrivage (fili-update)

The updates of [Filigrane](https://github.com/filigrane-os/filigrane): Void and Filigrane packages, restricted
packages, the distribution itself and the AI agents, in one list.

Only the command line exists for now, and it installs nothing:

    fili-update check             from what is already known on this machine (the package indexes of the last sync)
    fili-update check --refresh   asks the network, without root and without writing the system indexes
    fili-update check --json      for programs

`FILIGRANE_DIR` names the clone of the distribution; without it, it is found from `~/.local/bin/fili-restricted`.
