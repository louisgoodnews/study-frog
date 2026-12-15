#!/usr/bin/env bash
# Screen capture harness (DEC-0061): starts the StudyFrog window at each width in a scratch home with a scratch
# vault, drives it through `studyfrog ctl`, and saves one PNG per named screen (plan and checks: shots.py).
#
# Usage: UI_CAPTURE_WORK=<scratch folder> scripts/ui-capture/capture.sh [out-dir] [widths=1600x900,800x900]
#   UI_CAPTURE_WORK  scratch folder for the home, the vault and the logs (required; never the owner's home)
#   out-dir          where the PNGs and manifest.tsv go (default: $UI_CAPTURE_WORK/shots)
#   STUDYFROG_BIN    the binary (default: $CARGO_TARGET_DIR/debug/studyfrog, else <repo>/target/debug/studyfrog)
#   UI_CAPTURE_NOTES notes in the scratch vault, made once (default 200)
# Needs a desktop session (DISPLAY or WAYLAND_DISPLAY). It only starts and stops the window it opens.
# manifest.tsv: width, screen, status, picture path, note. Status: captured (the picture is the asked size),
# wrong size (the desktop gave another size; the note has both), not captured (the note says why).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
work="${UI_CAPTURE_WORK:?set UI_CAPTURE_WORK to a scratch folder}"
out="${1:-$work/shots}"
widths="${2:-1600x900,800x900}"
bin="${STUDYFROG_BIN:-${CARGO_TARGET_DIR:-$repo/target}/debug/studyfrog}"
notes="${UI_CAPTURE_NOTES:-200}"
pid=""
bad=""
width=""
dir=""
status=0

[ -x "$bin" ] || { echo "error: no executable at $bin (set STUDYFROG_BIN)" >&2; exit 2; }
mkdir -p "$work" "$out"
work="$(cd "$work" && pwd)"
out="$(cd "$out" && pwd)"
vault="$work/vault"
manifest="$out/manifest.tsv"
printf 'width\tscreen\tstatus\tpicture\tnote\n' >"$manifest"

# Everything the app and the client read or write lives under $work. The app home is relative, so the
# control socket path ("h-WIDTH/run/control.sock", relative to $work) stays under the 108-byte limit.
export HOME="$work/home" XDG_CONFIG_HOME="$work/xdg/config" XDG_DATA_HOME="$work/xdg/data" \
    XDG_STATE_HOME="$work/xdg/state" XDG_CACHE_HOME="$work/xdg/cache"
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_STATE_HOME" "$XDG_CACHE_HOME"
cd "$work"
trap 'if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; fi' EXIT

if [ ! -d "$vault" ]; then
    "$repo/scripts/gen-vault-10k.sh" "$vault" "$notes" 1 >/dev/null
fi

# ctl WORDS...: one control request; prints the answer (a refusal is an answer too).
ctl() { "$bin" ctl "$@" </dev/null 2>&1 || true; }
answered_ok() { case "$1" in *'"ok":true'*) return 0 ;; esac; return 1; }
record() { printf '%s\t%s\t%s\t%s\t%s\n' "$width" "$1" "$2" "$3" "$(printf '%s' "$4" | tr '\t\n' '  ' | head -c 200)" >>"$manifest"; }

wait_ready() {
    local i
    for i in $(seq 1 120); do
        answered_ok "$(ctl state)" && return 0
        kill -0 "$pid" 2>/dev/null || return 1
        sleep 0.5
    done
    return 1
}

# shoot NAME: saves the picture of the window, or records why it was not taken.
shoot() {
    local name="$1" path="$dir/$1.png" answer
    if [ -n "$bad" ]; then
        record "$name" "not captured" "" "$bad"
        return 0
    fi
    answer="$(ctl screenshot "$path")"
    if answered_ok "$answer" && [ -s "$path" ]; then
        # The picture is the window's framebuffer in physical pixels. The desktop may not give the asked size
        # (see DEC-0061): then the status says so, and the picture is not used for width checks.
        local got
        got="$(python3 "$here/shots.py" png "$path")"
        expected="$(python3 "$here/shots.py" scaled "$width" "${UI_CAPTURE_SCALE:-1}")"
        if [ "$got" = "$expected" ]; then
            record "$name" "captured" "$path" "asked $width at scale ${UI_CAPTURE_SCALE:-1}, picture $got"
        else
            record "$name" "wrong size" "$path" "asked $width at scale ${UI_CAPTURE_SCALE:-1}, picture $got"
        fi
    else
        record "$name" "not captured" "" "screenshot: $answer"
    fi
}

# replay: runs the plan. A refused request marks its shot as not captured; the next shot starts clean.
replay() {
    local f answer
    while IFS=$'\t' read -r -a f; do
        if [ "${#f[@]}" -eq 1 ]; then
            shoot "${f[0]}"
            bad=""
            continue
        fi
        [ -n "$bad" ] && continue
        answer="$(ctl "${f[@]:1}")"
        answered_ok "$answer" || bad="${f[*]:1}: $answer"
    done < <(python3 "$here/shots.py" plan)
}

run_width() {
    width="$1"
    dir="$out/$width"
    bad=""
    mkdir -p "$dir"
    export STUDYFROG_HOME="h-$width"
    if ! python3 "$here/shots.py" socket "$STUDYFROG_HOME/run/control.sock"; then
        record app "not captured" "" "control socket path too long"
        return 1
    fi
    "$bin" --size "$width" >"$work/app-$width.log" 2>&1 </dev/null &
    pid=$!
    if ! wait_ready; then
        record app "not captured" "" "window did not answer ctl state (see $work/app-$width.log)"
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
        pid=""
        return 1
    fi
    if ! answered_ok "$(ctl vault open "$vault")"; then
        record app "not captured" "" "vault open refused"
    else
        # The first-run wizard covers the screens in a fresh scratch home; finishing it (in the scratch home only)
        # lets the pictures show the screens themselves.
        ctl wizard finish >/dev/null
        replay
    fi
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    pid=""
}

IFS=, read -ra width_list <<<"$widths"
for w in "${width_list[@]}"; do
    run_width "$w" || status=1
done

echo "manifest: $manifest"
awk -F'\t' 'NR > 1 && $3 == "captured" { print "captured  " $4 }' "$manifest"
awk -F'\t' 'NR > 1 && $3 == "wrong size" { print "WRONG SIZE " $1 "/" $2 ": " $5 " (" $4 ")" }' "$manifest"
awk -F'\t' 'NR > 1 && $3 == "not captured" { print "NOT captured " $1 "/" $2 ": " $5 }' "$manifest"
exit "$status"
