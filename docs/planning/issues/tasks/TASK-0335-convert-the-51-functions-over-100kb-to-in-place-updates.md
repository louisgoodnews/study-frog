---
id: TASK-0335
type: task
title: "Convert the 51 functions over 100 KB to in-place state updates"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0064, GAP-012]
duplicate_of: null
references: [crates/studyfrog-ui/src/chrome.rs, crates/studyfrog-ui/src/editor.rs, crates/studyfrog-ui/src/history.rs, .cargo/config.toml]
commits: [002c996]
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-04
updated: 2026-12-14
---

# TASK-0335: Convert the 51 functions over 100 KB to in-place state updates

Part of BUG-0064. A debug build gives every by-value `State` temporary its own stack slot, so each
function that passes `State` by value carries a frame of up to about 225 KB. This task converts the
functions listed below to take `&mut State` (an in-place `apply`) and keeps the wrapper by value where
the function calls another module by value. The target is the 1 MB main-thread stack run in BUG-0064;
the 100 KB cutoff is a working threshold, not a measured limit.

Each function is worked on in its own git worktree and merged serially into `merge/agentic-starter`
after build, clippy and the lib tests pass (52 of 52 at the time of writing).

Functions over 100 KB (measured 2026-12-04, debug build):

- `history::go` (224.8 KB)
- `rehearsal_edit::update` (223.6 KB)
- `planner::exam_sched::update_impl` (214.2 KB)
- `transfer_ui::update` (214.0 KB)
- `vault::tick` (207.6 KB)
- `library_bulk::update` (196.0 KB)
- `stack_view_ui::update` (194.5 KB)
- `help_edit::update` (193.7 KB)
- `editor::update` (193.4 KB)
- `prompt_run::update` (193.1 KB)
- `prompts_ui::update` (192.7 KB)
- `nav::navigate` (192.6 KB)
- `run_update::update` (177.2 KB)
- `setup::memory::update` (176.4 KB)
- `modal::update` (176.3 KB)
- `view::wizard::update::update` (175.7 KB)
- `vault_ui::vault_opened` (165.3 KB)
- `agent_ui::calls::connections_group` (164.9 KB)
- `mcp_client_ui::update` (160.2 KB)
- `hooks::around` (146.7 KB)
- `setup::mock_exam::format_modal::update` (146.3 KB)
- `poll_ui::vault_polled` (145.7 KB)
- `planner_reviews::update` (144.7 KB)
- `agent_chat::send_chat_message` (144.5 KB)
- `browse::update` (144.2 KB)
- `run_update::choice::update` (144.1 KB)
- `help_ui::update` (143.7 KB)
- `planner_rehearse::memory` (143.7 KB)
- `setup::mock_exam::update` (143.6 KB)
- `setup::case::check::submit` (131.6 KB)
- `learn_editor::update` (130.8 KB)
- `library_ui::update` (130.3 KB)
- `mcp_ui::applied` (129.5 KB)
- `agent_run::send_wiki` (129.1 KB)
- `agent_run::chat` (128.5 KB)
- `planner::update_one` (128.2 KB)
- `editor_save::flush_before` (128.1 KB)
- `reminder_ui::arrived` (127.9 KB)
- `editor::loaded` (119.9 KB)
- `editor_save::save` (115.6 KB)
- `vault::open_group` (113.1 KB)
- `import_ui::update` (113.0 KB)
- `modal::click_toast` (112.9 KB)
- `agent_types::progress::built` (112.9 KB)
- `planner_reviews::open_stack` (112.5 KB)
- `agent_ui::update` (112.4 KB)
- `agent_ui::calls::exam_group` (112.0 KB)
- `diary_ui::update_diary` (112.0 KB)
- `chrome::update` (111.8 KB)
- `setup::case::update` (111.6 KB)
- `achievements::update` (100.6 KB)

## Progress (2026-12-07)

Measured on the working tree with `llvm-objdump` prologue frames (`studyfrog_ui` debug rlib, Windows, rustc 1.99.1; the reference machine differs). Of the 51 listed functions, 23 were still over 100,000 bytes at the start of this task, because earlier BUG-0064 batches had already moved most of them in place. Converted in this task: `setup::mock_exam::format_modal::update` (147,568 bytes, now in place as `format_modal::apply`), `setup::memory::update` (177,936 to 32,240) and `planner_rehearse::memory` (144,960 to 272). `update::vault::tick` fell from 209,456 to 177,328 but stays over 100 KB: its `run_clock::tick` calls `run_update::act` by value and its `mock_exam::clock::tick` calls `finish::finish` by value.

Still over 100 KB and not converted: `planner::exam_sched::update_impl::update`, `view::wizard::update::update`, `run_update::update`, `run_update::choice::update`, `vault_ui::vault_opened`, `editor::update`, `editor::loaded::loaded`, `hooks::around` (the step is a by-value fn pointer, so converting it needs every group function in place: a design choice, not made here), `poll_ui::vault_polled`, `agent_chat::send_chat_message`, `setup::mock_exam::update` (128,816: open, slides and finish stay by value), `setup::case::check::submit`, `agent_run::send_wiki`, `agent_run::chat`, `update::vault::open_group`, `agent_types::progress::built`, `agent_ui::update`, `agent_ui::calls::exam_group`, `setup::case::update`. Four names in the list no longer exist (`history::go`, `help_edit::update`, `editor_save::flush_before`, `modal::click_toast`) because they were already replaced by in-place functions.

## Progress (2026-12-07, second batch, branch `task-0335-in-place-batch-2`)

Measured with the same method on the studyfrog_ui debug rlib built from origin/main (06bd0f07) and again after the change. The `Group` type in `update/route.rs` is unchanged.

| Function | Before (bytes) | After (bytes) | Note |
|---|---:|---:|---|
| `update::vault::tick` | 146,528 | 560 | now `tick(&mut State) -> Vec<Effect>`; `tick_group` moves the state in and out |
| `setup::mock_exam::clock::tick` | 81,248 | 54,736 | now `tick_in_place`; the submit path still calls `finish::finish` by value |
| `run_clock::tick` | 26,672 | 53,200 | now `tick_in_place`; the timer end calls `run_update::act` by value, so the wrapper moves the state out with `mem::take` |
| `editor_save::tick` | 26,608 | 72 | now `tick_in_place` (already had an in-place body) |

The wrappers for `run_clock` and the mock-exam clock have larger frames than before: each holds a `State` default, the returned state and the moved-out copy. The deepest chain of one tick is smaller, because the 146 KB caller frame is gone, but the two wrappers are not a final shape. They go away when `run_update::act` (57,272 bytes before) and `setup::mock_exam::finish::finish` (83,696 bytes) are converted in place, which is the next step for this task and needs the same kind of review.

Still by value and not converted in this batch: `run_update::act`, `setup::mock_exam::finish::finish` and the rest of the list above.

## Progress (2026-12-14)

Phase 1 (edit and read only, no build). Checked each listed function's signature on branch
`task/task-0335-in-place-updates` (based on `origin/main` f451eee) with a source search. A signature
that takes `&mut State` shows the conversion is in place; it does not show the frame size. The frame
size is measured in the build wave (see the plan below).

Result: 49 of the 51 listed functions no longer take `State` by value (45 take `&mut State`; 4 names
no longer exist because they were already replaced in place). Two still take `State` by value:
`library_bulk::update` and `nav::navigate`.

| # | Listed function | Converted | Where now | Found via |
|---|---|---|---|---|
| 1 | `history::go` | yes (name gone) | `history.rs:185` `update(&mut State)` | 8b68cff, 36ba72f |
| 2 | `rehearsal_edit::update` | yes | `rehearsal_edit.rs:90` | 8b68cff |
| 3 | `planner::exam_sched::update_impl` | yes (name gone) | `planner_exam.rs:218` `update(&mut State)` | 8b68cff |
| 4 | `transfer_ui::update` | yes | `transfer_ui.rs:86` | 8b68cff |
| 5 | `vault::tick` | yes | `update/vault.rs:61` `tick(&mut State)` | 4d49cec, 8111506 (vault group) |
| 6 | `library_bulk::update` | **no** | `library_bulk.rs:166` `update(State, BulkMsg) -> (State, Vec<Effect>)` | not converted |
| 7 | `stack_view_ui::update` | yes | `stack_view_ui.rs:92` | 8b68cff |
| 8 | `help_edit::update` | yes (name gone) | `help_edit.rs:109` `save(&mut State)` | 2026-12-07 note |
| 9 | `editor::update` | yes | `editor.rs:85` | 8b68cff |
| 10 | `prompt_run::update` | yes | `prompt_run.rs:199` | 8b68cff |
| 11 | `prompts_ui::update` | yes | `prompts_ui.rs:78` | 8b68cff |
| 12 | `nav::navigate` | **no** | `nav.rs:75` `navigate(State, Screen) -> (State, Vec<Effect>)` | not converted |
| 13 | `run_update::update` | yes | `run_update.rs:28` | 36ba72f |
| 14 | `setup::memory::update` | yes | `setup/memory.rs:61` | 2026-12-07 batch |
| 15 | `modal::update` | yes | `modal.rs:33` | 8b68cff |
| 16 | `view::wizard::update::update` | yes | `view/wizard/update.rs:20` | 8b68cff |
| 17 | `vault_ui::vault_opened` | yes | `vault_ui.rs:76` | 611ed89 (vault group) |
| 18 | `agent_ui::calls::connections_group` | yes | `agent_ui/calls.rs:9` | 8b68cff |
| 19 | `mcp_client_ui::update` | yes | `mcp_client_ui.rs:96` | 8b68cff |
| 20 | `hooks::around` | yes | `hooks.rs:11` (`step` is `fn(&mut State, Msg)`) | 36ba72f |
| 21 | `setup::mock_exam::format_modal::update` | yes | `setup/mock_exam/format_modal/apply.rs:16` `apply(&mut State)` | 2026-12-07 batch |
| 22 | `poll_ui::vault_polled` | yes | `poll_ui.rs:26` | 611ed89 |
| 23 | `planner_reviews::update` | yes | `planner_reviews.rs:167` | 8b68cff |
| 24 | `agent_chat::send_chat_message` | yes | `agent_chat.rs:14` | 8b68cff |
| 25 | `browse::update` | yes | `browse.rs:47` | 8b68cff |
| 26 | `run_update::choice::update` | yes | `run_update/choice.rs:106` | 36ba72f |
| 27 | `help_ui::update` | yes | `help_ui.rs:141` | 8b68cff |
| 28 | `planner_rehearse::memory` | yes | `planner_rehearse.rs:57` | 2026-12-07 batch |
| 29 | `setup::mock_exam::update` | yes | `setup/mock_exam.rs:22` | 2026-12-07 batch |
| 30 | `setup::case::check::submit` | yes | `setup/case/check.rs:17` | 8b68cff |
| 31 | `learn_editor::update` | yes | `learn_editor.rs:167` | 8b68cff |
| 32 | `library_ui::update` | yes | `library_ui.rs:132` | 8b68cff |
| 33 | `mcp_ui::applied` | yes | `mcp_ui.rs:78` | 611ed89 |
| 34 | `agent_run::send_wiki` | yes | `agent_run.rs:42` | 4d49cec |
| 35 | `agent_run::chat` | yes | `agent_run.rs:123` | 4d49cec |
| 36 | `planner::update_one` | yes | `planner.rs:126` | 8b68cff |
| 37 | `editor_save::flush_before` | yes (name gone) | `editor_save.rs:39` `save(&mut State)` | 2026-12-07 note |
| 38 | `reminder_ui::arrived` | yes | `reminder_ui.rs:73` | 8b68cff |
| 39 | `editor::loaded` | yes | `editor/loaded.rs:11` | 8b68cff |
| 40 | `editor_save::save` | yes | `editor_save.rs:39` | 8b68cff |
| 41 | `vault::open_group` | yes | `update/vault.rs:9` | 4d49cec, 8111506 |
| 42 | `import_ui::update` | yes | `import_ui.rs:111` | 8b68cff |
| 43 | `modal::click_toast` | yes (name gone) | `modal.rs:12` `click_toast_in_place(&mut State)` | 2026-12-07 note |
| 44 | `agent_types::progress::built` | yes | `agent_types/progress.rs:64` | 8b68cff |
| 45 | `planner_reviews::open_stack` | yes | `planner_reviews.rs:149` | 8b68cff |
| 46 | `agent_ui::update` | yes | `agent_ui.rs:59` | 8b68cff |
| 47 | `agent_ui::calls::exam_group` | yes | `agent_ui/calls.rs:54` | 8b68cff |
| 48 | `diary_ui::update_diary` | yes | `diary_ui.rs:8` | 8b68cff |
| 49 | `chrome::update` | yes | `chrome.rs:167` | 8b68cff |
| 50 | `setup::case::update` | yes | `setup/case.rs:75` | 8b68cff |
| 51 | `achievements::update` | yes | `achievements.rs:63` | 8b68cff |

"Found via" is only a hint: it names the batch commit from `git log --oneline --grep 'TASK-038'` that
probably made the change, or the 2026-12-07 batch in the notes above. It was NOT traced per function in
phase 1 (no `git log -S` per function was run). The "Converted" column is from the current signatures only.

Other functions taking `State` by value, not in the list: `update::update` (`update.rs:21`, the dispatch
spine), `canvas::flow::enter`, `quit_ui::update`, `setup::refresh_preview`, `setup::start_setup`.
`update::update` is the spine that calls every group, so its own frame is a measurement question for the wave.

### Measurement plan (for the build wave, not run in phase 1)

1. Build (debug, the same target the coordinator set for this run; no `.cargo/config.toml` change):
   `cd /home/user/study-frog/worktrees/task-0335-in-place-updates && CARGO_TARGET_DIR=/home/user/study-frog/target CARGO_PROFILE_TEST_DEBUG=0 cargo build -p studyfrog-ui`
2. Rlib: `/home/user/study-frog/target/debug/deps/libstudyfrog_ui-*.rlib` (if several hashes match, use the newest by mtime).
3. Measure: `python3 scripts/measure/frame_sizes.py --rlib <rlib path> --top 40 --objdump /usr/bin/llvm-objdump`
   Also filter the 51 names with `--filter` if a short list is needed.
4. Decision rule: convert in place only the functions still above 100,000 bytes in the measurement. If none of the
   listed functions is above 100,000 bytes, close TASK-0335 with the measurement as the resolution. If
   `library_bulk::update` or `nav::navigate` is above the cutoff, convert it in its own change and record it.
5. Gate before commit: `scripts/check.sh` (same target directory), then the usual commit with `Refs: TASK-0335`.

### Wave 1 measurement (2026-12-14)

Commit measured: 002c996 (the tree had no code change from phase 1). Linux, debug, rustc 1.99.1, the
container (not homebox-ref). Build: `CARGO_TARGET_DIR=/home/user/study-frog/target CARGO_PROFILE_TEST_DEBUG=0
cargo build -p studyfrog-ui` (1m 40s). Rlib: `libstudyfrog_ui-2d76f5d11134ee94.rlib` (newest by mtime).
Command: `python3 scripts/measure/frame_sizes.py --rlib <rlib> --top 40 --objdump /usr/bin/llvm-objdump`.

Top 40 frames (bytes, copies, name):

```text
frame  copies  name
54,136  4  studyfrog_ui::model::apply
44,200  7  studyfrog_ui::control_stdio::engine_new
39,912  27  studyfrog_ui::planner::apply::apply
31,352  6  studyfrog_ui::app::app_new_with
26,920  3  studyfrog_ui::notify::push
26,904  3  studyfrog_ui::library_bulk::update
26,840  3  studyfrog_ui::canvas::flow::enter
26,840  3  studyfrog_ui::nav::navigate
26,840  3  studyfrog_ui::quit_ui::update
26,840  3  studyfrog_ui::setup::refresh_preview
16,232  28  studyfrog_ui::control_plan::plan_for
15,416  0  studyfrog_ui::control_stdio::run
15,112  1  studyfrog_ui::app::run_with::{closure#0}
14,920  37  studyfrog_ui::exec_folders::execute
13,944  3  studyfrog_ui::update::update
13,544  10  studyfrog_ui::control_plan::create
13,496  2  studyfrog_ui::transfer_types::refused
13,448  2  <studyfrog_ui::model::Model as core::default::Default>::default
13,448  37  <studyfrog_ui::state::State as core::default::Default>::default
13,432  2  studyfrog_ui::setup::start_setup
13,416  2  core::mem::take::<studyfrog_ui::state::State>
13,272  39  studyfrog_ui::nav::screen_effects
12,328  23  studyfrog_ui::exec_mark::execute
11,352  11  studyfrog_ui::view::folders::tree_menu::draw_folder_menu
10,552  9  studyfrog_ui::app_shot::go
10,136  35  studyfrog_ui::modal_mark::apply
10,120  4  studyfrog_ui::planner_ops::changed
9,848  16  studyfrog_ui::pdf_ui::apply::opened
9,064  11  studyfrog_ui::run_update::engine::act_in_place
9,032  8  studyfrog_ui::app_shot::exam::setup
8,808  13  studyfrog_ui::exec::execute
8,456  6  studyfrog_ui::planner_rehearse::rehearse_in_place
8,424  11  studyfrog_ui::editor::loaded::loaded
8,344  1  core::slice::sort::stable::driftsort_main (7 instances, sort_by_key closures, 8,344 each)
```

Filtered: `library_bulk::update` 26,904 bytes (3 copies); `nav::navigate` 26,840 bytes (3 copies);
`nav::navigate_in_place` 1,496 bytes (2 copies).

Decision (case a): no function in the task's list is above 100,000 bytes. The largest frame in the whole
rlib is 54,136 bytes. The two functions still taking `State` by value are well under the cutoff, so they
are left as they are. Remaining by-value functions outside the list (`update::update` 13,944 bytes) are
also far below the threshold. TASK-0335 is closed as `completed`.

## Resolution

Closed by measurement, not by conversion. The 100 KB working threshold is met for all 51 listed functions
(see the Wave 1 measurement). The earlier 2026-12-07 frames of 100 KB and more were removed by the batches
listed in the table above (TASK-0344, TASK-0345, TASK-0378, TASK-0380 to TASK-0382 and the bridge removal).
Commit: 002c996 (phase 1 record); the closing commit is the one that adds this section and the CHANGELOG line.
