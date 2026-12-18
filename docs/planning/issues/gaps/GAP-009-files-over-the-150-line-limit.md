---
id: GAP-009
type: gap
title: "279 source files are over the 150-line limit"
status: resolved
resolution: delivered
priority: medium
area: code
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0321]
duplicate_of: null
references: [docs/rules/principles.md, DEC-0022]
commits: []
pull_requests: []
labels: [tooling]
created: 2026-12-03
updated: 2026-12-18
---

# GAP-009: 279 source files are over the 150-line limit

## Current state

Recount (2026-12-17, at `58db7b3f`, `git ls-files '*.rs'`, C locale): **279** tracked `.rs` files are over
150 lines. `scripts/source/baseline.txt` has exactly 279 `lines` entries, the same set of files, so none is
unlisted and none is stale. By crate: `studyfrog-ui` 225, `studyfrog-service` 54. The source check passes
(3377 files). The 2026-12-15 figures below are superseded; they counted in a way that did not match the
tracked tree.

Recount (2026-12-15, after PR #17, #18, #21 and #25 merged): 406 tracked `.rs` files are over 150 lines. The remaining files are `studyfrog-ui` 318 and `studyfrog-service` 88; `studyfrog-store` (PR #21), `studyfrog-rehearsal` and `studyfrog-report` are now clean. The older 2026-12-14 recount follows:

Recount (2026-12-14): 447 tracked `.rs` files are over 150 lines and `scripts/source/baseline.txt` has 447 `lines` entries (the largest file is 250 lines, `crates/studyfrog-ui/tests/homework_screen.rs`); by crate: 318 `studyfrog-ui`, 90 `studyfrog-service`, 17 `studyfrog-report`, 15 `studyfrog-store`, 7 `studyfrog-rehearsal`, the rest elsewhere. The earlier 699 and the "about 133" in STATUS.md were both stale. The paragraph below is the 2026-12-05 snapshot.

Snapshot (2026-12-05): 699 tracked `.rs` files are longer than 150 lines (the largest is 272 lines, `crates/studyfrog-ui/src/library_bulk.rs`), counted with `git ls-files '*.rs'` at 2026-12-05. `scripts/source/baseline.txt` has 713 `lines` entries, which lets the listed files not grow. Of those entries, 15 are stale (the file is now at or under 150 lines) and `crates/studyfrog-ui/src/pdf_ui/ink/apply.rs` (155 lines) is over the limit with no entry.

## Desired state

Every `.rs` file has at most 150 lines (principle 9) and the `lines` entries are gone. Split a file into a module directory when it has more than one purpose.

## Acceptance

Accepted when every source file in the project is at most 150 lines, with no entry left in `scripts/source/baseline.txt` for a file over the limit. Accepted as the owner's rule on 2026-12-16.

## Impact

Long files are harder to review and to keep single-purpose. Until each is split, any change to it must not add lines.

## Resolution

Open.

## Progress (2026-12-05)

The regressions in DEC-0029 are cleared: the over-limit files are split under their ceilings, the stale
baseline entries are removed, and the source check passes (2158 files). The burn-down of the remaining
exempt baseline entries stays open under DEC-0028.

## Progress (2026-12-06, DEC-0028 burn-down, crate `repo-lint`)

Per-crate pass under DEC-0028 option C. `repo-lint` (tools/repo-lint, a standalone crate outside the
workspace) was the smallest crate with baseline entries: one `lines` entry, for `bench_compare.rs` (195
lines). The file is split into a root (`bench_compare.rs`, 30 lines) and `bench_compare/` modules
`bootstrap.rs`, `compare.rs`, `input.rs`, `report.rs`, `stats.rs` and `verdict.rs` (20 to 45 lines each).
The public paths `run`, `format_line` and `Verdict` are kept. The `lines` entry and its 16 doc and page
entries are removed. Repo-lint fmt, tests (12) and clippy with `-D warnings` pass, and the source check
passes.

Over-limit files remaining: 0 in `repo-lint`, 362 in `studyfrog-ui` (last, per DEC-0028), and 695 in the
whole tree (695 `lines` entries, so every remaining over-limit file is still recorded).

## Progress (2026-12-06, DEC-0028 burn-down, crates `studyfrog-board`, `studyfrog-candle`, `studyfrog-slm`, `studyfrog-srs`, `examples/studyfrog-ext-example`)

Done, one commit per crate, smallest first. Each crate had 2 `lines` entries, and all 10 files are split
into modules at or under 150 lines with public paths kept:
- `studyfrog-board`: `model.rs` (root over `types`, `query`, `build`, `describe`), `tests/board.rs`
  (moved to `tests/board/main.rs` with `limits`, `moves`, `columns`).
- `studyfrog-candle`: `tests/common/mod.rs` (`class`, `facts_a`, `facts_b`, `set`), `tests/minilm.rs`
  (moved to `tests/minilm/main.rs` with `labelled`, `quality`, `latency`, `wiring`, `support`).
- `studyfrog-slm`: `src/score.rs` (`verdict`, `types`, `calibrate`, `combine`, `answer`), `tests/score.rs`
  (moved to `tests/score/main.rs` with `runtimes`, `contract`, `bands`, `properties`).
- `studyfrog-srs`: `src/optimizer.rs` (`adam`, `bounds`, `curve`, `loss`, `records`),
  `tests/priority_slice.rs` (moved to `tests/priority_slice/main.rs` with `weights`, `ordering`, `properties`).
- `examples/studyfrog-ext-example`: `src/delimited.rs` (root over `sniff`, `rows`, `header`, `repair`,
  `cells`), `tests/example.rs` (moved to `tests/example/main.rs` with `registry`, `tabular`, `bugs`,
  `cloze`, `properties`).

The 10 `lines` entries, and the 18 doc and page entries for `delimited.rs`, are removed. Over-limit
files remaining in the tree: 685 (685 `lines` entries). GAP-009 stays open until `studyfrog-ui` and the
other crates are done.

## Progress (2026-12-06, DEC-0028 burn-down, crate `studyfrog-ui`, started)

Crate `studyfrog-ui` had 362 over-limit `.rs` files (including `tests/`) when this pass began. First
slice: `src/view_time.rs` (151 lines) is split into the `view_time/` directory: `limits.rs` (consts),
`types.rs` (`ViewRecord`, `ViewTracker`), `clock.rs` (`activity`, `tick`) and `visit.rs` (`sync` and its
private helpers, which gained `///` comments). Public paths are kept with `pub use` from the module
root. Its `lines` entry, and the 2 `doc` and 2 `page` entries for the helpers, are removed. Source
check passes (2294 files) and `cargo check -p studyfrog-ui --all-targets` passes on Windows. The other
361 `studyfrog-ui` files stay open.

## Progress (2026-12-06, crate `studyfrog-ui`, batch 2)

`src/setup/mock_exam/types.rs` (151 lines) is split into the `types/` directory: `msg.rs` (`MockExamMsg`),
`source.rs` (`SlideChoice`, `ExamSource`), `effect.rs` (`MockExamEffect`) and `ui.rs` (`MockExamUi`), with public
paths kept through `pub use` from the module root. Its `lines` baseline entry is removed. Source check passes
(2298 files); `cargo check -p studyfrog-ui --all-targets` passes on Windows. Status stays open.

## Progress (2026-12-06, crate `studyfrog-ui`, test files)

Three 151-line integration test files are split: `tests/chrome.rs` keeps the sidebar, menu and notice tests
and `tests/chrome/search.rs` the search test; `tests/tooltips.rs` keeps the tooltip text tests and
`tests/tooltips/hover.rs` the hover and click tests; `tests/reports_ui.rs` keeps the screen tests and
`tests/reports_ui/executor.rs` the executor test. The child modules are declared with `#[path]`, since a test
crate root resolves `mod` relative to `tests/`. Their three `lines` baseline entries are removed. The source
check passes (2301 files) and `cargo check -p studyfrog-ui --all-targets` passes on Windows.

## Progress (2026-12-06, crate `studyfrog-ui`, three more test files)

`tests/lifecycle_events_ui.rs` (rehearsal, backup and focus events move to `lifecycle_events_ui/raised.rs`),
`tests/mcp_analytics.rs` (the retention test moves to `mcp_analytics/retention.rs`) and
`tests/stack_tabs_scoped.rs` (the stack Reports tab test moves to `stack_tabs_scoped/reports.rs`) are each at
most 125 lines. Their three `lines` baseline entries are removed. Source check passes (2304 files) and
`cargo check -p studyfrog-ui --all-targets` passes on Windows.

## Progress (2026-12-06, crate `studyfrog-ui`, test helpers)

`tests/home_columns.rs` (fixture in `home_columns/summary.rs`), `tests/mcp_common/mod.rs` (snapshot helpers in
`mcp_common/index.rs`) and `tests/control_socket.rs` (ctl argument test in `control_socket/ctl_args.rs`) are each at
most 122 lines. Their three `lines` baseline entries are removed. `control_socket` is Unix-only and is checked by
the Linux CI run; the Windows check does not compile it.

## Progress (2026-12-06, crate `studyfrog-ui`, two view files)

`src/view/case_view.rs` (153 lines) keeps the case view and moves the evaluation view (`verdict`, `report_view`) to
`case_view/report.rs`; `src/view/home_hero.rs` (153 lines) moves the statistic ring (`ring_card`, `RING_SIZE`,
`RING_WIDTH`) to `home_hero/ring.rs`. The moved items gained `///` comments and pages, and their `doc`, `page` and
`lines` baseline entries are removed. Source check passes (2309 files); `cargo check -p studyfrog-ui --all-targets`
passes on Windows.

## Progress (2026-12-06, crate `studyfrog-ui`, three more source files)

`view/wizard/steps.rs` (153 lines) moves the summary step to `steps/summary.rs`; `view/md_editor/mod.rs` (153 lines)
moves the macro expansion to `md_editor/macros.rs`; `script_launch.rs` (154 lines, ceiling 160) moves
`command_for` to `script_launch/command.rs` and keeps it public through `pub use`. Their `lines` entries, and the
`doc` and `page` entries for `status_word` and `status_color` (now documented), are removed. Source check passes
(2312 files) and `cargo check -p studyfrog-ui --all-targets` passes on Windows.

## Progress (2026-12-06, crate `studyfrog-ui`, batch 3)

`view/classroom_setup.rs` (154 lines) moves the source list to `classroom_setup/sources.rs`; `app_shot/pdf.rs` (155 lines)
moves the ink and review shots to `app_shot/pdf/ink.rs` (`pub use` keeps `ink_setup`, `ink_draw` and `review_open`);
`notify_types.rs` (156 lines) moves the stored-record helpers to `notify_types/stored.rs` (`pub use` keeps `to_stored`,
`from_stored` and `target_text`). Their `lines` entries are removed; the undocumented `SCREENS` and `target_from` gained
`///` comments and pages, so their `doc` and `page` entries are removed too. Source check passes (2315 files) and
`cargo check -p studyfrog-ui --all-targets` passes on Windows.

## Progress (2026-12-06, crate `studyfrog-ui`, batch 4)

`view/occlusion_edit.rs` (156 lines) moves the picture canvas to `occlusion_edit/canvas.rs`; `view/run.rs` (156 lines)
moves the keyboard shortcuts to `run/shortcuts.rs`. The `lines` entries are removed, and `canvas` and `shortcuts`, which
gained `///` comments, lose their `doc` and `page` entries. Source check passes (2317 files).

## Progress (2026-12-06, crate `studyfrog-ui`, batch 5)

`exec_doc.rs` (157 lines) moves the rehearsal document effects to `exec_doc/rehearsal.rs` (`pub use` keeps them public); `view/console.rs` (157 lines) moves the ScriptStudio editor band to `console/studio.rs`. The `lines` entries are removed; `REFERENCE_MIN` and `editor_column` gained `///` comments, so their `doc` and `page` entries are removed. Source check passes (2319 files).

## Progress (2026-12-06, crate `studyfrog-ui`, batch 6)

`mcp_prompts.rs` (159 lines) moves the eleven prompt getters and their type to `mcp_prompts/gets.rs`; `view/burger_menu.rs` (159 lines) moves the screen list to `burger_menu/screens.rs`. The `lines` entries are removed; `GETS`, `PromptFn` and `SCREENS` gained `///` comments, so their `doc` and `page` entries are removed. Source check passes (2321 files).

## Progress (2026-12-06, crate `studyfrog-ui`, batch 7)

`view/agent_prompts.rs` (158 lines) moves the prompt card and its options to `agent_prompts/entry.rs`; `view/classroom_tasks.rs` (158 lines) moves the badges to `classroom_tasks/badges.rs` (`pub use` keeps `status_badge`). The `lines` entries are removed, and `entry` (now documented) loses its `doc` and `page` entries. Source check passes (2323 files).

## Progress (2026-12-06, crate `studyfrog-ui`, batch 8)

`view/folders/tree_menu.rs` (158 lines) moves the file menu to `tree_menu/file_menu.rs`; `diary_scales_more.rs` (162 lines) moves the stress, motivation and sleep scales to `diary_scales_more/wellbeing.rs` (`pub use` keeps the public constants). The `lines` entries are removed; `draw_file_menu` gained a `///` comment and loses its `doc` and `page` entries. Source check passes (2325 files).

## Progress (2026-12-06, crate `studyfrog-ui`, batch 9)

`view/games/companion.rs` (161 lines) moves `draw_companion_card` to `companion/card.rs` (`pub use` keeps the path); `view/stack_roadmap_view.rs` (162 lines) moves `axis_ticks` to `stack_roadmap_view/axis.rs`. The `lines` entries are removed, and `axis_ticks` (now documented) loses its `doc` and `page` entries. Source check passes (2327 files).

## Progress (2026-12-07, parallel crate burn-down merged to main)

Per-crate branches from the parallel pass are merged into `main` (head `deaf69f2`, CI run 47713646172 succeeded):
`studyfrog-md`, `studyfrog-script`, `studyfrog-app`, `studyfrog-pdf`, `studyfrog-report`, `studyfrog-core` (16 files),
`studyfrog-service` (source and integration tests), `studyfrog-store`, `studyfrog-agent`, `studyfrog-achieve`,
`studyfrog-calendar`, `studyfrog-config`, `studyfrog-graph`, `studyfrog-net`, and `studyfrog-rehearsal`. Each
merge kept public paths through `pub use`, and each stale `lines` entry was removed. `scripts/source/check_source.py`
passes on 2610 `.rs` files.

Still over the limit, from the branch reports: `studyfrog-service` `src` 53 and `tests` 37, `studyfrog-report` 18,
`studyfrog-store` 15, `studyfrog-rehearsal` 7, `studyfrog-agent` 3 (133 in total). `studyfrog-ui` was not re-measured in
this pass. GAP-009 stays open until the `lines` baseline has no entries left.

## Progress (2026-12-07, DEC-0028 burn-down, crate `studyfrog-agent`)

Smallest crate with `lines` entries (3 entries, against 7 `studyfrog-rehearsal`, 15 `studyfrog-store`, 17
`studyfrog-report`, 90 `studyfrog-service` and 330 `studyfrog-ui`). Three files are split with public paths kept:
`src/mcp_route.rs` (247 lines) keeps the router (`handle_line`, `handle_message`, `RESOURCE_NOT_FOUND`) and
moves the rest to `mcp_route/` (`dispatch`, `initialize`, `prompts`, `resources`, `tools`);
`src/sidecar_types.rs` (246 lines) becomes a re-exporting root over `sidecar_types/` (`status`, `handle`,
`ports`, `config`, `validate`, `errors`); `tests/sidecar_process.rs` (240 lines) moves to
`tests/sidecar_process/main.rs` with `backend`, `command`, `ports`, `process`, `status`, `support` and
`validation`. The three `lines` entries and the 22 `doc` and `page` entries for `mcp_route.rs` are removed; the
eleven functions that lacked a `///` comment now have one and a page.

Remaining `lines` entries: 459 (`studyfrog-ui` 330, `studyfrog-service` 90, `studyfrog-report` 17,
`studyfrog-store` 15, `studyfrog-rehearsal` 7, `studyfrog-agent` 0). Gate on Windows: `cargo fmt --check` clean,
`cargo clippy -p studyfrog-agent -- -D warnings` (and `--all-targets`) passes, `cargo test -p studyfrog-agent`
passes except `sidecar_idle` `os::supervisor_tick_detects_unexpected_child_exit`, which spawns the Unix `true`
command and fails on Windows (that file is unchanged). `scripts/check.sh` was not run here (Linux only).
`scripts/source/check_source.py` passes (2630 files).

## Scope (2026-12-07, updated 2026-12-15)

Not a release blocker. The owner moved the remaining work to after the release. Progress: the rehearsal slice (PR #17) and the report slice (PR #18) are merged. Store slice merged (PR #21, `4df76b66`). Service slice started: two files (`classroom_group`, `classroom_turns`) merged in PR #25. Still open: 406 files over the limit (`studyfrog-ui` 318, `studyfrog-service` 88).

## Progress (2026-12-16, GAP-009 integration merged to main)

The 12 GAP-009 batches are merged into `main` (head `0cb7bf82`, full gate passed). Over-limit tracked `.rs` files are 279,
matching the 279 `lines` entries in `scripts/source/baseline.txt` (down from 406 on 2026-12-15). The batches split the
`studyfrog-ui` and `studyfrog-service` files that blocked the GAP-010 slices; the stale `doc`, `page` and `lines` entries
for the moved files are removed. The `studyfrog-ui` literal ratchet (`scripts/i18n/literal-baseline.txt`) records the
files the splits created at their current counts; the total stays 1,668. Remaining work: the 279 `lines` entries, mostly
in `studyfrog-ui` (225) and `studyfrog-service` (54). Status stays `planned` until the acceptance condition holds.

## Progress (2026-12-18, GAP-009 nearly closed)

- Over-limit `.rs` files in `scripts/source/baseline.txt`: 279 at the start; 1 now
  (`crates/studyfrog-service/src/lib.rs`, 180 lines, its private `mod` lines need a design decision).
- Merged to main: the studyfrog-service splits (c045efb3, 9af44890) and the studyfrog-ui splits
  (466f7a8a, ec8a7444, merged in 2771cecf). The literal ratchet and plural allowlist follow the split files.
- Open: `lib.rs` (studyfrog-service). The gap stays `planned` until that baseline entry is removed.

## Progress (2026-12-18, resolved)

Resolved 2026-12-18: the baseline has no `lines` rows. The last file, studyfrog-service `lib.rs`, is split (the `pub mod` lines live in two index modules, re-exported), and studyfrog-ui's files were split earlier. Merged to main (commits c045efb3, 9af44890, 2771cecf, 562df98d).
