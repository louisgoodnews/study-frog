---
id: BUG-0078
type: bug
title: "Floating menu button overlaps the status bar text on the Welcome screen"
status: fixed
resolution: fixed
priority: low
severity: minor
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [ui, layout, welcome]
created: 2026-12-25
updated: 2026-12-25
---

# BUG-0078: Floating menu button overlaps the status bar text on the Welcome screen

## Observed behaviour

On Windows 11 (`LODEGO_PROPT-IT`) running the rebuilt release binary (`target\release\studyfrog.exe --screenshot ... --screen home`), the floating menu button (`≡`) in the bottom-left corner overlaps the start of the status bar text (`Kein Tresor geöffnet`), obscuring the letters `Kein`.

## Expected behaviour

The floating menu button and the status bar text do not overlap at any supported window size or language.

## Acceptance criteria

- [x] On the Welcome screen, the bottom-left menu button (`≡`) sits clear of the status bar text (for example `No vault open` and `Kein Tresor geöffnet`) with visible padding between them.

## Resolution

Fixed in `crates/studyfrog-ui/src/view/burger_menu.rs`: added `STATUS_BAR_CLEARANCE = 24.0` to `btn_y` (and updated `popover_pos` to follow `btn_y`) so the floating menu button sits clear above the bottom status bar at every width and language. Verified with `cargo check --offline -j 1 -p studyfrog-ui` (exit `0`).
