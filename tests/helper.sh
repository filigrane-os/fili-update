#!/bin/sh
# The root helper and `apply` against fake xbps-install, snapper and pkexec: nothing of the machine is touched.
cd "$(dirname "$0")/.." || exit 1
ROOT="$PWD"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
HELPER="$ROOT/data/fili-update-helper"
BIN="${CARGO_TARGET_DIR:-$ROOT/target}/release/fili-update"
[ "$(id -u)" != 0 ] || { echo "skipped: the helper ignores fake programs when run as root"; exit 0; }
mkdir -p "$T/bin" "$T/repo" "$T/home"
cat > "$T/bin/xbps-install" <<'F'
#!/bin/sh
echo "xbps-install $*" >> "$FAKE_LOG"
case "$1" in
  -un|-Mun) echo "linux6.18-6.18.99_1 update x86_64 repo 10 5" ;;
  -Syu)
    [ "$FAKE_XBPS" = outdated ] && exit 16
    [ "$FAKE_XBPS" = full ] && { echo "write: No space left on device"; exit 28; }
    echo "linux6.18-6.18.99_1: updated successfully." ;;
esac
exit 0
F
cat > "$T/bin/snapper" <<'F'
#!/bin/sh
echo "snapper $*" >> "$FAKE_LOG"
[ "$FAKE_SNAPPER" = broken ] && exit 1
case "$*" in *"-t pre"*) echo 42 ;; esac
F
printf '#!/bin/sh\n[ "$FAKE_PKEXEC" = refused ] && exit 126\nexec "$@"\n' > "$T/bin/pkexec"
printf '#!/bin/sh\necho "fili-incident $*" >> "$FAKE_LOG"\n' > "$T/bin/fili-incident"
printf '#!/bin/sh\necho "notify-send $*" >> "$FAKE_LOG"\n' > "$T/bin/notify-send"
chmod +x "$T/bin/"*
: > "$T/snapper.conf"
export PATH="$T/bin:$PATH" FAKE_LOG="$T/log" SNAPPER_CONF="$T/snapper.conf" HOME="$T/home" \
    XDG_STATE_HOME="$T/state" XDG_CACHE_HOME="$T/cache" XDG_CONFIG_HOME="$T/config" FILI_UPDATE_HELPER="$HELPER" \
    FILI_UPDATE_CHANNEL_FILE="$T/xbps.d/05-fili-channel.conf" FILI_UPDATE_CHANNELS="$T/channels.conf" \
    FILI_UPDATE_CONSENT="$T/lib/auto-consent" FILI_UPDATE_RULES="$T/rules.d/50-fili-update-auto.rules" \
    FILI_UPDATE_POWER="$T/power"
unset FILIGRANE_DIR PKEXEC_UID

fail=0
check() { if eval "$2"; then echo "ok - $1"; else echo "not ok - $1"; fail=1; fi; }
run() { : > "$T/log"; out="$("$@" 2>&1)"; rc=$?; }
ran() { grep -q -- "$1" "$T/log"; }

run "$HELPER" upgrade
check "upgrade is framed by two snapshots" '[ $rc = 0 ] && ran "-t pre" && ran "-t post --pre-number 42" && ran "cleanup number"'
FAKE_XBPS=outdated run "$HELPER" upgrade
check "xbps goes first when it is outdated" '[ $rc = 0 ] && ran "xbps-install -yu xbps" && ran "xbps-install -yu$"'
FAKE_SNAPPER=broken run "$HELPER" upgrade
check "no upgrade without the snapshot it should have" '[ $rc = 70 ] && ! ran xbps-install'
SNAPPER_CONF="$T/none" run "$HELPER" upgrade
check "upgrade without snapper when not configured" '[ $rc = 0 ] && ! ran snapper && ran "xbps-install -Syu"'
run "$HELPER" local "--repository=$T/repo" some-pkg
check "local installs from a repository of the user" '[ $rc = 0 ] && ran "xbps-install -yu --repository=$T/repo some-pkg"'
for bad in "--repository=$T/repo" "-f some-pkg" "--repository=/usr some-pkg" "--repository=relative some-pkg" "--rootdir=/x some-pkg"; do
    # shellcheck disable=SC2086
    run "$HELPER" local $bad
    check "local refuses: $bad" '[ $rc = 2 ] && ! ran xbps-install'
done
run "$HELPER" upgrade --force
check "upgrade takes no argument" '[ $rc = 2 ] && ! ran xbps-install'

run "$BIN" apply </dev/null
check "apply does nothing without a yes" '[ $rc = 0 ] && ! ran "xbps-install -Syu"'
run "$BIN" apply --yes
check "apply upgrades and asks for a restart" '[ $rc = 0 ] && echo "$out" | grep -q "^\[1/1\]" && echo "$out" | grep -q Restart'
run "$BIN" status
check "status keeps the snapshot and the restart" 'echo "$out" | grep -q "before it: 42" && echo "$out" | grep -q Restart'
FAKE_PKEXEC=refused run "$BIN" apply --yes
check "a refused password is not an incident" '[ $rc = 1 ] && ! ran fili-incident && ! ran "xbps-install -Syu"'
FAKE_XBPS=full run "$BIN" apply --yes
sleep_for=0; while ! ran fili-incident && [ $sleep_for -lt 50 ]; do sleep_for=$((sleep_for + 1)); sleep 0.1; done
check "a failure is explained and recorded" '[ $rc = 1 ] && echo "$out" | grep -q "disk is full" && ran "fili-incident notify"'
FILI_UPDATE_HELPER="$T/absent" run "$BIN" apply --yes
check "a missing helper is said as such" '[ $rc = 1 ] && echo "$out" | grep -q "is not installed"'
# The clone of Filigrane: what is left to run depends on what the pull brought (src/finish.rs)
origin() { git -c user.name=t -c user.email=t@example.org -c commit.gpgsign=false -C "$T/origin" "$@"; }
publish() { mkdir -p "$(dirname "$T/origin/$1")"; echo "$1" >> "$T/origin/$1"; origin add . && origin commit -qm "$1"; }
mkdir -p "$T/origin"; origin init -q; publish README.md
git clone -q "$T/origin" "$T/clone"
publish docs/bar.md
FILIGRANE_DIR="$T/clone" run "$BIN" apply --yes
check "a pull of documentation leaves nothing to run" '[ $rc = 0 ] && [ -e "$T/clone/docs/bar.md" ] && echo "$out" | grep -qx "Filigrane updated" && ! echo "$out" | grep -q "To finish"'
publish dotfiles/config/quickshell/shell.qml
FILIGRANE_DIR="$T/clone" run "$BIN" apply --yes
check "a change of the shell only runs its part" '[ $rc = 0 ] && echo "$out" | grep -qx "Filigrane fetched. To finish, run: $T/clone/bootstrap.sh --fili-shell"'

# Channels (docs/channels.md): the helper writes or removes the repository file, fili-update reads it
echo "test https://example.org/repo-test" > "$T/channels.conf"
run "$HELPER" channel test
check "channel test writes the repository of channels.conf" '[ $rc = 0 ] && grep -qx "repository=https://example.org/repo-test" "$T/xbps.d/05-fili-channel.conf" && head -1 "$T/xbps.d/05-fili-channel.conf" | grep -qx "# fili-update channel: test"'
run "$BIN" channel get --json
check "fili-update reads the channel" 'echo "$out" | grep -q "\"channel\":\"test\""'
run "$HELPER" channel dev
check "a channel missing from channels.conf falls back to the GitHub release" 'grep -qx "repository=https://github.com/filigrane-os/filigrane/releases/download/repo-dev" "$T/xbps.d/05-fili-channel.conf"'
run "$HELPER" channel stable
check "channel stable removes the file" '[ $rc = 0 ] && [ ! -e "$T/xbps.d/05-fili-channel.conf" ]'
run "$BIN" channel
check "no file is stable" 'echo "$out" | grep -q "^stable"'
for bad in "beta" "" "test extra" "../x"; do
    # shellcheck disable=SC2086
    run "$HELPER" channel $bad
    check "channel refuses: '$bad'" '[ $rc = 2 ] && [ ! -e "$T/xbps.d/05-fili-channel.conf" ]'
done
run "$BIN" channel set beta
check "fili-update channel set refuses an unknown channel" '[ $rc != 0 ] && [ ! -e "$T/xbps.d/05-fili-channel.conf" ]'
FILIGRANE_DIR="$T/none" run "$BIN" channel set test
check "fili-update channel set goes through the helper" '[ $rc = 0 ] && grep -q "channel: test" "$T/xbps.d/05-fili-channel.conf"'
"$HELPER" channel stable >/dev/null

# Automatic updates (docs/automatic-updates.md): consent, conditions, the auto-upgrade verb; nothing real is installed
mkdir -p "$T/power/AC"; echo Mains > "$T/power/AC/type"; echo 1 > "$T/power/AC/online"
run "$BIN" auto tick --idle
check "automatic updates are off by default" '[ $rc = 0 ] && echo "$out" | grep -q "fili-update auto on" && ! ran xbps-install'
run "$HELPER" auto-upgrade
check "auto-upgrade refuses without consent" '[ $rc = 77 ] && ! ran xbps-install'
run "$BIN" auto on
check "auto on writes the consent and the polkit rule" '[ $rc = 0 ] && grep -q "^$(id -u) $(id -un)$" "$T/lib/auto-consent" && grep -q "org.filigrane.update.auto" "$T/rules.d/50-fili-update-auto.rules" && grep -q "\"$(id -un)\"" "$T/rules.d/50-fili-update-auto.rules"'
run "$BIN" auto tick
check "not without idle by default" '[ $rc = 0 ] && ! ran "xbps-install -Syu"'
echo 0 > "$T/power/AC/online"; mkdir -p "$T/power/BAT0"; echo Battery > "$T/power/BAT0/type"
run "$BIN" auto tick --idle
check "not on battery by default" '[ $rc = 0 ] && ! ran "xbps-install -Syu"'
echo 1 > "$T/power/AC/online"
run "$BIN" auto tick --idle --dry-run
check "a dry run installs nothing" '[ $rc = 0 ] && echo "$out" | grep -q 1 && ! ran "xbps-install -Syu" && [ ! -e "$T/state/filigrane/fili-update/auto.json" ]'
run "$BIN" auto tick --idle
check "auto tick installs through auto-upgrade and notifies" '[ $rc = 0 ] && ran "xbps-install -Syu" && ran "notify-send -a Arrivage" && grep -q "\"ok\":true" "$T/state/filigrane/fili-update/auto.json"'
run "$BIN" auto tick --idle
check "not twice the same day" '[ $rc = 0 ] && ! ran "xbps-install -Syu"'
run "$BIN" auto set notify maybe
check "auto set refuses a bad value" '[ $rc != 0 ]'
run "$BIN" auto set frequency weekly
check "auto set writes the [auto] table" '[ $rc = 0 ] && grep -q "frequency = \"weekly\"" "$T/config/filigrane/fili-update.toml"'
run "$BIN" auto off
check "auto off removes the consent and the rule" '[ $rc = 0 ] && [ ! -e "$T/lib/auto-consent" ] && [ ! -e "$T/rules.d/50-fili-update-auto.rules" ] && grep -q "enabled = false" "$T/config/filigrane/fili-update.toml"'
run "$HELPER" auto-upgrade
check "auto-upgrade refuses once off" '[ $rc = 77 ] && ! ran xbps-install'
run "$HELPER" auto-consent maybe
check "auto-consent takes on or off" '[ $rc = 2 ]'

if command -v python3 >/dev/null; then
    for f in "$T"/state/filigrane/incidents/*.json; do
        run python3 -I "$ROOT/scripts/fili-api-lint" incident "$f"
        check "the incident has the format of Filigrane" '[ $rc = 0 ]'
    done
fi
exit $fail
