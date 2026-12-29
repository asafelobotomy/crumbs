#!/bin/sh
# Opens crumBS's window under Xvfb on a stand-in crumbs (fake-crumbs.sh, the Settings page's
# fixtures) and checks: the dashboard's reads run; a change asks first, Cancel runs nothing and
# Confirm runs exactly the page.toml command; a second launch hands its tab to the open window
# and exits; the guided cleanup asks once for everything marked and runs it; nothing it started
# outlives it; no QML warning was logged.
# Needs: xorg-server-xvfb, xdotool, imagemagick (for shots), a font.
# Its scratch folder (mktemp, a few small files) is left for the system to clear.
#
#   sh gui/tests/smoke.sh BUILD_DIR [SHOTS_DIR]
set -eu
build=$(cd "${1:?usage: smoke.sh BUILD_DIR [SHOTS_DIR]}" && pwd)
shots=${2:-}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT

export HOME="$work/home" XDG_RUNTIME_DIR="$work/rt" XDG_CONFIG_HOME="$work/home/.config"
export XDG_STATE_HOME="$work/home/.local/state" XDG_CACHE_HOME="$work/home/.cache"
export DISPLAY=:97 QT_QPA_PLATFORM=xcb QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1 LC_ALL=C.UTF-8
export CRUMBS_GUI_CRUMBS="$here/fake-crumbs.sh" FAKE_CRUMBS_FIXTURES="$here/../../tests/uq/fixtures"
export FAKE_CRUMBS_LOG="$work/calls" CRUMBS_GUI_SOCKET="$work/rt/gui.sock" CRUMBS_GUI_UQ_TOKENS="$work/none.json"
mkdir -p "$HOME" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
: > "$FAKE_CRUMBS_LOG"

fail() {
    echo "FAIL: $*"
    echo "--- calls"; cat "$FAKE_CRUMBS_LOG"
    echo "--- output"; cat "$work"/log* 2>/dev/null
    exit 1
}
wait_for() { # seconds, description, command...
    t=$1; what=$2; shift 2; i=0
    until "$@" >/dev/null 2>&1; do
        i=$((i + 1)); [ $i -lt $((t * 4)) ] || fail "$what"; sleep 0.25
    done
}
called() { grep -qxF -- "$1" "$FAKE_CRUMBS_LOG"; }
shot() { [ -z "$shots" ] || { mkdir -p "$shots"; import -window root "$shots/$1.png"; }; }
click() { xdotool mousemove "$1" "$2" click 1; }

"$build/crumbs-gui" --version | grep -q '^crumbs-gui [0-9]' || fail "--version"
if "$build/crumbs-gui" --tab nonsense >/dev/null 2>&1; then fail "an unknown tab was taken"; fi

Xvfb :97 -noreset -screen 0 1180x780x24 >/dev/null 2>&1 &
sleep 1

# 1. The window opens on the dashboard and reads the cheap things, and only those.
"$build/crumbs-gui" >"$work/log1" 2>&1 &
pid=$!
wait_for 15 "the window opens" xdotool search --name "^crumBS$"
wait_for 10 "the dashboard reads the drives" called "drives --json"
wait_for 10 "the dashboard reads the space" called "scan --json"
wait_for 10 "the dashboard reads the advice" called "advice --json"
wait_for 10 "the dashboard reads the history" grep -q "^history " "$FAKE_CRUMBS_LOG"
sleep 1.5
if grep -q "^dupes\|^apps\|^scan --system\|^orphans\|^big" "$FAKE_CRUMBS_LOG"; then
    fail "a read ran that should wait for its tab"
fi
shot dashboard

# 2. A second launch hands over and exits; the first opens the tab it named.
"$build/crumbs-gui" --tab big >"$work/log2" 2>&1 || fail "the second launch failed"
kill -0 $pid || fail "the first window went away"
[ "$(pgrep -cx crumbs-gui)" = 1 ] || fail "more than one window is running"
wait_for 10 "the open window shows Big files" grep -q "^big " "$FAKE_CRUMBS_LOG"
sleep 1
shot big

# 3. Clean up: the question first. Cancel runs nothing.
"$build/crumbs-gui" --tab clean >>"$work/log2" 2>&1 || fail "the third launch failed"
sleep 1.5
shot clean
click "${SMOKE_CLEAN_X:-1085}" "${SMOKE_CLEAN_Y:-420}"
sleep 1.2
shot confirm
xdotool key Escape
sleep 1
if grep -q "^clean" "$FAKE_CRUMBS_LOG"; then fail "a cancelled cleanup ran"; fi

# 4. Confirm runs the command of page.toml, with the kind as its one argument, then reads again.
before=$(grep -cx -- "scan --json" "$FAKE_CRUMBS_LOG")
click "${SMOKE_CLEAN_X:-1085}" "${SMOKE_CLEAN_Y:-420}"
sleep 1.2
xdotool key Tab
sleep 0.2
xdotool key Return
wait_for 10 "the confirmed cleanup runs" grep -q "^clean" "$FAKE_CRUMBS_LOG"
wait_for 10 "the space is read again" \
    sh -c "[ \$(grep -cx -- 'scan --json' '$FAKE_CRUMBS_LOG') -gt $before ]"
sleep 1
shot cleaned
[ "$(grep -c "^clean" "$FAKE_CRUMBS_LOG")" = 1 ] || fail "the cleanup ran more than once"

# 5. The guided cleanup: marks on every step, one question; Cancel runs nothing, Confirm runs
#    your kinds in one run each way and the system's in one (so one password), then reads again.
"$build/crumbs-gui" --tab wizard >>"$work/log2" 2>&1 || fail "the wizard launch failed"
wait_for 10 "the guided cleanup reads the system's files" called "scan --system --json"
wait_for 10 "the guided cleanup looks for leftovers" called "orphans --json"
sleep 1.5
shot wizard-files
: > "$FAKE_CRUMBS_LOG"
click 1137 747; sleep 0.7             # Next: System
click 227 202; click 227 243; sleep 0.3 # two of the system's kinds
shot wizard-system
click 1137 747; sleep 0.7             # Next: Big files
click 227 202; sleep 0.3
for _ in 1 2 3; do click 1137 747; sleep 0.7; done   # Duplicates, Leftovers, Review
shot wizard-review
click 1110 747; sleep 1.2             # Clean up now: the one question
shot wizard-ask
xdotool key Escape; sleep 1
if grep -q "^clean\|--trash\|--clean" "$FAKE_CRUMBS_LOG"; then fail "a cancelled guided cleanup ran"; fi
click 1110 747; sleep 1.2
xdotool key Tab; sleep 0.2; xdotool key Return
wait_for 15 "the guided cleanup trashes the big file" grep -q "^big --yes --json --trash /" "$FAKE_CRUMBS_LOG"
sleep 2
shot wizard-done
called "clean --yes --json cache thumbnails trash temp browser-cache" || fail "your kinds deleted for good didn't run as one"
called "clean --yes --json appimage-old logs" || fail "your kinds for the trash didn't run as one"
called "clean --system --yes --json pkg-cache orphan-pkgs" || fail "the system's kinds didn't run as one"
[ "$(grep -c "^clean" "$FAKE_CRUMBS_LOG")" = 3 ] || fail "the guided cleanup ran clean more or less than three times"
if grep -q -- "--force\|--permanent\|--close-running\| -i" "$FAKE_CRUMBS_LOG"; then fail "the guided cleanup forced something"; fi

# 6. Closing it ends everything it started, and it logged no warning.
kill $pid
wait $pid 2>/dev/null || true
sleep 0.5
if pgrep -f fake-crumbs.sh >/dev/null; then fail "a crumbs it started is still running"; fi
if grep -E "qrc:|ReferenceError|TypeError|Binding loop|Unable to assign|is not a type" "$work/log1"; then
    fail "the window logged warnings"
fi
echo "--- calls"
cat "$FAKE_CRUMBS_LOG"
echo "smoke: ok"
