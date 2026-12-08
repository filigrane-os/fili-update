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
chmod +x "$T/bin/"*
: > "$T/snapper.conf"
export PATH="$T/bin:$PATH" FAKE_LOG="$T/log" SNAPPER_CONF="$T/snapper.conf" HOME="$T/home" \
    XDG_STATE_HOME="$T/state" XDG_CACHE_HOME="$T/cache" FILI_UPDATE_HELPER="$HELPER"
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
if [ -f "$ROOT/../filigrane/scripts/fili-api-lint" ]; then
    for f in "$T"/state/filigrane/incidents/*.json; do
        run python3 -I "$ROOT/../filigrane/scripts/fili-api-lint" incident "$f"
        check "the incident has the format of Filigrane" '[ $rc = 0 ]'
    done
fi
exit $fail
