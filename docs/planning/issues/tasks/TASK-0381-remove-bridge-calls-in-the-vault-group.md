---
id: TASK-0381
type: task
title: "Remove the bridge calls in the vault group (10 sites) and their callees"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: [TASK-0380]
blocks: []
relates_to: [TASK-0379, TASK-0378, EPIC-086]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, scripts/measure/frame_sizes.py]
commits: [81115062]
pull_requests: []
labels: [ui, perf]
created: 2026-12-10
updated: 2026-12-10
---

# TASK-0381: Remove the bridge calls in the vault group (10 sites) and their callees

## Description

Part of TASK-0379, second group. `update/vault.rs` has 10 `update::bridge::in_place` call sites (the vault and settings
groups). Convert each by-value callee to `&mut State` in place, then remove its bridge call.

## Definition of done

- [x] The vault-group bridge calls are removed (9 in `update/vault.rs`; the tenth was removed by TASK-0380); their callees take `&mut State`
- [x] Frames of the vault group and its chain measured before and after (`scripts/measure/frame_sizes.py`, DEC-0060)
- [x] `cargo test -p studyfrog-ui` passes at least 1,257 passed, 0 failed
- [x] `scripts/check.sh` passes; CHANGELOG names TASK-0381

## Resolution

Done in commit 81115062 (refactor(ui): remove the vault group's bridge calls).

- Call sites: 9 in `update/vault.rs` removed (the tenth, `SetSpeechModel`, was removed by TASK-0380). `import_ui::update` is shared with `update/import.rs`, so that one call site is converted too (TASK-0382 now has 40 sites, not 41).
- Callees now `&mut State`: `reminder_ui::arrived` (its private `arrived_in_place` folded in), `app_settings_ui::saved`, `touch_seen`, `set_track_views`, `reading_test::set_answer_engine`, `set_choice_grading`, `view_time::clock::activity`, `import_ui::update`. `nav::navigate_in_place` is called directly (the by-value `nav::navigate` stays for its other callers). The private `change` and `select` helpers in `app_settings_ui` take `&mut State`; `app_settings_ui::update` keeps its by-value signature.
- Frames, Linux debug rlib (DEC-0060), rustc 1.99.1, LLVM 23.1.5: the vault chain, each function counted once, falls from 713,552 to 14,272 bytes. Before-sum includes `nav::navigate` (26,840 bytes); after-sum excludes it because the vault group no longer reaches it (41,112 if it were counted). Tables: scratchpad `frames-0381-before-all.txt` and `frames-0381-after-all.txt`.
- Tests: `cargo test -p studyfrog-ui` 1,257 passed, 0 failed, before and after. No test changed.
- Gate: `scripts/check.sh` passes (3,204 tests across the workspace, 0 failed).

## Notes

- Part of TASK-0379 (split by group, 2026-12-10).
- Base commit 134fec29; TASK-0381 commit 81115062. Closed by the planning commit that follows it.
