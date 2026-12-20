# Update channels

A channel says which versions of Filigrane a computer receives: `stable` (the default), `test` or `dev`. It moves
two things together, like the channels of Omarchy: the xbps repository of Filigrane the packages come from, and the
branch of the git clone of the distribution (when the machine has one).

    fili-update channel                  the channel (stable, test, dev); a note when the clone does not follow it
    fili-update channel get --json       {channel, branch, expected, mismatch}
    fili-update channel set test         the administrator's password, then the clone, then `check --refresh` to see what it brings

In the window: Settings (Ctrl+,) > Channel, or the menu Updates > Update Channel….

## How Omarchy does it

`omarchy-channel-set stable|rc|edge|dev` (Omarchy 3.x) runs two scripts, then a full update:

| Channel | `omarchy-branch-set` (git of `~/.local/share/omarchy`) | `omarchy-refresh-pacman` (copies `pacman-<c>.conf` and `mirrorlist-<c>`) |
|---------|-----------------------|------------------------------------------------------------------|
| stable  | `master`              | Arch from `stable-mirror.omarchy.org` (a snapshot held back), Omarchy packages from `pkgs.omarchy.org/stable` |
| rc      | `rc`                  | Arch from `rc-mirror.omarchy.org`, Omarchy packages from `pkgs.omarchy.org/edge` |
| edge    | `master`              | Arch from `mirror.omarchy.org` (current), Omarchy packages from `pkgs.omarchy.org/edge` |
| dev     | `dev`                 | as edge |

`omarchy-refresh-pacman` then runs `pacman -Syyuu`, which also downgrades what is newer than the channel. Two lessons:
a channel is a pair (code branch, package repository), and the stable channel also holds back the base distribution
(the Arch snapshot), not only Omarchy's own packages.

## Filigrane

| Channel | Git branch of `filigrane` | xbps repository of Filigrane (GitHub release of `filigrane-os/filigrane`) | Void |
|---------|---------------------------|-----------------------------------------------------------------------------|------|
| stable  | `main`                    | `repo` (the address of `fili-repo`, `/etc/xbps.d/10-fili.conf`)             | current |
| test    | `test`                    | `repo-test`                                                                 | current |
| dev     | `develop`                 | `repo-dev`                                                                  | current |

- **Flow**: a change lands on `develop` (dev channel), is promoted to `test` for a few days of trial by volunteers, then
  merged to `main` (stable). The applications are pinned by tag in `apps/<app>/upstream` on each branch, so a branch
  carries its own versions of the applications.
- **Packages**: for `test` and `dev`, the root helper writes `/etc/xbps.d/05-fili-channel.conf`:

      # fili-update channel: test
      # Written by fili-update-helper (Arrivage, fili-update channel set): do not edit.
      repository=https://github.com/filigrane-os/filigrane/releases/download/repo-test

  Its name sorts before `10-fili.conf`: xbps takes a package from the first repository that has it, so the channel's
  repository wins and stable stays behind it for anything it lacks. `stable` removes the file. The addresses come from
  `/usr/share/filigrane/channels.conf` of the `fili-repo` package (`name url` per line), so moving the repositories is
  a package update; without that file the helper uses the GitHub addresses above. All channels are signed with the same
  key (installed by `fili-repo`): no new key to accept.
- **Going back**: xbps never downgrades by itself (unlike `pacman -Syyuu`). Back on stable, the newer packages stay
  until stable catches up; to force older versions, `xbps-install -f` per package, by hand. The window says so.
- **The clone**: checked before anything changes. It moves (`git switch <branch>`, tracking `origin/<branch>`) only when
  it is on one of the three channel branches and has no local changes; a clone on any other branch (work in progress)
  is never touched. When the channel's branch is not published yet (`test` today), the packages change and the clone
  stays where it is, with a note. After the switch, the Filigrane source of Arrivage shows the commits to pull, then
  `bootstrap.sh` as usual.
- **Void**: Void is rolling and has no held-back snapshot like Omarchy's stable mirror, so all channels use the
  current Void repository. A held-back Void for stable (a dated mirror of `repo-default`) is possible later; it would
  be one more line in `channels.conf` and in the helper's file.

## Distribution side (filigrane-os/filigrane)

- `distro/build-repo.sh` writes `/usr/share/filigrane/channels.conf` into `fili-repo`, from `DISTRO_REPO_URL`
  (`<url>`, `<url>-test`, `<url>-dev`).
- `.github/workflows/repo.yml` publishes per channel once the repository variable `REPO_CHANNELS` is `1`: `main` to
  `repo`, `test` to `repo-test`, `develop` to `repo-dev`. Until then nothing changes: `main` and `develop` both publish to
  `repo` (so stable receives the development packages, as today) and `test` publishes nothing.
- Creating the `test` branch and the first `repo-test` / `repo-dev` releases is a maintainer's decision: nothing is
  published by this work.

## Contract

| What | Where | Who writes |
|------|-------|------------|
| channel of the packages | `/etc/xbps.d/05-fili-channel.conf` (absent = stable), first line `# fili-update channel: NAME` | `fili-update-helper channel NAME` (root, pkexec, action `org.filigrane.update`) |
| addresses | `/usr/share/filigrane/channels.conf` | the `fili-repo` package |
| branch | the clone of the distribution (`FILIGRANE_DIR`, else found from `~/.local/bin/fili-restricted`) | `fili-update channel set` (as the user) |

Test overrides (only as a user, ignored by the helper as root): `FILI_UPDATE_CHANNEL_FILE`, `FILI_UPDATE_CHANNELS`.
