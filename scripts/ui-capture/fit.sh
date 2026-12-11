#!/usr/bin/env bash
# Width-sensitive captures through the app's own --screenshot mode (DEC-0061). That mode re-fits the window to
# --size (app/window fit_window), so the picture is the size asked; the ctl captures are not, on this desktop.
# A settings tab is chosen by writing settings_tab into the scratch app.toml; an existing app.toml also skips the
# first-run wizard. Each picture is checked against the asked size; a difference is marked wrong size.
#
# Usage: UI_CAPTURE_WORK=<scratch folder, after capture.sh> scripts/ui-capture/fit.sh [out-dir] [widths=1600x900,800x900]
# Output: <out-dir>/fit/<width>/<name>.png and <out-dir>/fit-manifest.tsv (same columns as manifest.tsv).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
work="${UI_CAPTURE_WORK:?set UI_CAPTURE_WORK to the scratch folder used by capture.sh}"
out="${1:-$work/shots}"
widths="${2:-1600x900,800x900}"
bin="${STUDYFROG_BIN:-${CARGO_TARGET_DIR:-$repo/target}/debug/studyfrog}"
width=""
# The picture is in physical pixels: asked size times the display scale (UI_CAPTURE_SCALE, default 1).
scale="${UI_CAPTURE_SCALE:-1}"

# name, the --screen word, and the settings tab ("-" for none)
SHOTS=(
    "prompts prompts -"
    "homework homework -"
    "achievements achievements -"
    "rehearse-setup rehearse -"
    "reports-performance reports:performance -"
    "reports-memory reports:memory -"
    "reports-bio reports:bio -"
    "settings-appearance settings appearance"
    "settings-study settings study"
    "settings-rehearsal settings rehearsal"
    "settings-answers settings answers"
    "settings-diary settings diary"
    "settings-data settings data"
    "settings-subjects settings subjects"
)

[ -x "$bin" ] || { echo "error: no executable at $bin (set STUDYFROG_BIN)" >&2; exit 2; }
mkdir -p "$out"
work="$(cd "$work" && pwd)"
out="$(cd "$out" && pwd)"
vault="$work/vault"
manifest="$out/fit-manifest.tsv"
[ -d "$vault" ] || { echo "error: no scratch vault at $vault; run capture.sh first" >&2; exit 2; }
printf 'width\tscreen\tstatus\tpicture\tnote\n' >"$manifest"

export HOME="$work/home" XDG_CONFIG_HOME="$work/xdg/config" XDG_DATA_HOME="$work/xdg/data" \
    XDG_STATE_HOME="$work/xdg/state" XDG_CACHE_HOME="$work/xdg/cache"
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_STATE_HOME" "$XDG_CACHE_HOME"
cd "$work"

record() { printf '%s\t%s\t%s\t%s\t%s\n' "$width" "$1" "$2" "$3" "$(printf '%s' "$4" | tr '\t\n' '  ' | head -c 200)" >>"$manifest"; }

# write_config HOME TAB: the scratch app.toml (the vault, and the settings tab when one is named).
write_config() {
    mkdir -p "$1/config"
    {
        printf 'vault = "%s"\nrecent = ["%s"]\n' "$vault" "$vault"
        [ "$2" = "-" ] || printf 'settings_tab = "%s"\n' "$2"
    } >"$1/config/app.toml"
}

# shoot NAME SCREEN TAB: one picture through --screenshot at the current width.
shoot() {
    local name="$1" screen="$2" tab="$3" home path got
    home="f-$width"
    path="$out/fit/$width/$name.png"
    mkdir -p "$(dirname "$path")"
    write_config "$home" "$tab"
    if ! STUDYFROG_HOME="$home" timeout 120 "$bin" --screenshot "$path" --screen "$screen" --size "$width" \
        >"$work/fit-$width-$name.log" 2>&1 </dev/null || [ ! -s "$path" ]; then
        record "$name" "not captured" "" "screenshot run failed (see $work/fit-$width-$name.log)"
        return 0
    fi
    got="$(python3 "$here/shots.py" png "$path")"
    expected="$(python3 "$here/shots.py" scaled "$width" "$scale")"
    if [ "$got" = "$expected" ]; then
        record "$name" "captured" "$path" "asked $width at scale $scale, picture $got"
    else
        record "$name" "wrong size" "$path" "asked $width at scale $scale, picture $got"
    fi
}

IFS=, read -ra width_list <<<"$widths"
for w in "${width_list[@]}"; do
    width="$w"
    for entry in "${SHOTS[@]}"; do
        read -r name screen tab <<<"$entry"
        [ -n "${FIT_ONLY:-}" ] && [ "$name" != "$FIT_ONLY" ] && continue
        shoot "$name" "$screen" "$tab"
    done
done

echo "manifest: $manifest"
awk -F'\t' 'NR > 1 { n[$3]++ } END { for (s in n) print s ": " n[s] }' "$manifest"
awk -F'\t' 'NR > 1 && $3 == "captured" { print "captured  " $4 }' "$manifest"
awk -F'\t' 'NR > 1 && $3 == "wrong size" { print "WRONG SIZE " $1 "/" $2 ": " $5 }' "$manifest"
awk -F'\t' 'NR > 1 && $3 == "not captured" { print "NOT captured " $1 "/" $2 ": " $5 }' "$manifest"
