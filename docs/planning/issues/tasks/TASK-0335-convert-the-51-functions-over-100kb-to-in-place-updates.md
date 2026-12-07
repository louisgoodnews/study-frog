---
id: TASK-0335
type: task
title: "Convert the 51 functions over 100 KB to in-place state updates"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0064, GAP-012]
duplicate_of: null
references: [crates/studyfrog-ui/src/chrome.rs, crates/studyfrog-ui/src/editor.rs, crates/studyfrog-ui/src/history.rs, .cargo/config.toml]
commits: []
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-04
updated: 2026-12-07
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
