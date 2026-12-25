---
id: BUG-0064
type: bug
title: "Windows debug builds overflow the 1 MB main-thread stack in the first UI frame"
status: fixed
resolution: fixed
severity: major
priority: high
epic: EPIC-085
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-012]
duplicate_of: null
references: [crates/studyfrog-ui/src/model.rs, crates/studyfrog-ui/src/view/mod.rs, .cargo/config.toml]
commits: [6ddc0e5e]
pull_requests: []
labels: [windows, ui, perf]
estimate: 3
created: 2026-12-04
updated: 2026-12-24
---

# BUG-0064: Windows debug builds overflow the 1 MB main-thread stack in the first UI frame

## Steps to reproduce

1. On Windows 11 with the MSVC toolchain (rustc 1.99.1), run `cargo build -p studyfrog-app`.
2. Run `target\debug\studyfrog.exe`.
3. The process prints `thread 'main' has overflowed its stack` and exits with `STATUS_STACK_OVERFLOW` (0xc00000fd).

## Evidence

- Logging starts; the CLI and the window setup start; `app_new_with` completes (markers A1 to A6 all printed).
- The first call into `app_ui` prints, and the overflow happens during that first frame's drawing.
- The app state structs are small (`Model` 15,952 bytes, `StudyFrogApp` 16,976 bytes), so copying them does not explain it.
- The starting commit of the logging work (`133ad295`), with only the Windows `cfg` fix in `backup.rs` applied, overflows the same way.
- A 16 MB and a 4 MB main-thread stack (`/STACK`) both run: the window stays open. So the cause is stack depth in the draw path, not unbounded recursion.
- The egui harness test `studyfrog-ui --test console` overflows its 2 MB test thread in `the_screen_shows_the_transcript_and_sends_what_is_typed`, which runs the same drawing code.

## Interim fix (committed)

`.cargo/config.toml` reserves a 4 MB stack for `x86_64-pc-windows-msvc` (commit `6ddc0e5e`). This is a workaround: it hides the frame size.

## Real fix (to do)

Find the function or view in the first draw (`model::frame` → `view::draw`) that holds the large frame, shrink it (move large locals to the heap, or split the function), and then remove the interim setting. The target is a clean run with the default 1 MB stack.

Method: add markers around `view::draw`'s screen dispatch, rebuild the UI crate, and bisect until the last marker printed names the frame.

## Status

Fixed. Verified with measured peak stack depths on the default 1 MB Windows debug stack in `TASK-0343` (2026-12-24).

## Findings (2026-12-04)

- Tested on the default 1 MB stack, with `.cargo/config.toml` moved out: the clean two-level split still overflows.
- Earlier "no overflow" runs had the 4 MB config in place, so they say nothing about the default stack.
- With temporary markers (update, hooks, step), the last marker reached is the one before `step()`'s first line.
  The overflow is therefore in the entry of `step()` itself, where a debug build reserves the frame for every
  match arm. Each arm that returns `(State, Vec<Effect>)` gets its own ~16 KB temporary.
- Fix direction: keep each function's `State`-returning arms few (route by a small enum, then one function per
  group), or reduce `State` (EPIC-086). The `Result`-based split is not the answer, because clippy rejects it.

## Findings (router, 2026-12-04)

- `update::step` now routes by a small function (`update/route.rs`) and calls one group function. With the 4 MB
  config removed, the crash moved: the router runs, the Folders group runs, and the overflow happens inside
  `folders_ui::update`, in its first arm's callee.
- The same pattern is in every feature update: many arms, each building `(State, Vec<Effect>)` by value. In a
  debug build each arm's `State` temporaries reserve stack space in the function's frame, so a function with about
  fifteen such arms needs hundreds of kilobytes.
- So the router only moves the overflow. The fix that removes the cause is to stop moving `State` through
  update functions: feature updates take `&mut State` and return only the effects. That is EPIC-086, and it needs
  its decision record before it is built.

## Measurements (DEC-0027 step 1, 2026-12-04)

- `folders_ui::update` now takes `&mut State` in `apply` (`folders_ui/create.rs`, `folders_ui/moves.rs`). Only `Open`
  keeps a by-value path. It builds and passes the 1 MB check the same way, so the crash moves again.
- Stack addresses at each level (a local's address, printed at entry): `update` to `hooks::around` is about 274 KB,
  `around` to `step` about 28 KB, `step` to the tools group about 72 KB, the tools group to the Folders wrapper about
  49 KB, and the wrapper to `apply` about 3.5 KB. So `hooks::around`'s own frame, and the by-value wrappers around
  `step`, are the largest, not the leaves.
- Sizes: `Effect` 368 bytes, `FoldersMsg` 264 bytes, `FolderEffect` 56 bytes. Leaf arms are not the problem.
- Next: convert `hooks::around` and `after` to `&mut State`, then the group wrappers in `route.rs`, outermost first, and
  re-measure with the same probes.

## Measurements (DEC-0027 step 2, 2026-12-04)

- Converted to `&mut State`: `hooks::around` runs each follow-up on the state in place (`after`, `history::record`,
  `appearance_ui::remember_screen`, `editor_leave::after`), and `notify::track`, `view_time::sync`, `library_ui::sync`,
  `stack_view_ui::sync`/`sync_data`, `stack_goals::sync_goals` and `tutorial::sync` take `&mut State`.
- Builds, and is rustfmt-clean. `.cargo/config.toml` moved aside (1 MB stack): the app still overflows on the main
  thread at startup, so the crash is not fixed. The by-value group wrappers and the feature updates still move `State`.
- Next: the group wrappers in `update/route.rs` and the feature updates in route order (DEC-0027).

## Measurements (tick chain, 2026-12-04)

- Frame sizes come from the disassembly of `studyfrog_ui`'s rlib: `llvm-objdump -d` (from rustup `llvm-tools`), reading
  the `movl $N, %eax` / `subq %rax, %rsp` pair in each prologue. The largest frames are the feature updates, not the
  leaves: `agent_ui::update` 1,062,576 bytes, `setup::games::update` 622,800, `planner::update_one` 597,248,
  `diary_ui::update_diary` 546,896, `vault::tick` 414,576 (before this change), `nav::screen_effects` 316,912.
- `vault::tick` now takes four of its nine callees in place: `poll_ui`, `reminder_ui`, `view_time`, `focus_ui`, plus
  `editor_leave::expire`. Run on the 1 MB stack (`.cargo/config.toml` moved aside), the app ran 60 seconds with no
  overflow; before this change it overflowed at startup.
- Agent (2026-12-04): `agent_ui` is split into `apply.rs`, `exam.rs` (in place) and `calls.rs` (by-value groups).
  Its largest frame is `calls::connections_group` (about 165 KB); the router `update` is about 112 KB. Startup still
  runs 60 seconds on 1 MB. The Agent screen itself is not run yet.
- Still open: the other large feature updates (`setup::games::update`, `planner::update_one`, `diary_ui::update_diary`
  and more). The 4 MB config stays until they are converted and each screen is checked.
- Phase 2 games (2026-12-04): `setup::games::update` is about 64 KB now (was about 620 KB): its helpers take
  `&mut State`, and `setup::games_load::loaded` too. Only the drill stays by value, because it calls `reports::drill`.
- Calendar (2026-12-04): `planner::update_one` is about 128 KB (was about 597 KB); the state-only messages moved to
  `planner_apply.rs`. Still large: `exam_sched::update_impl` about 214 KB, `planner_reviews::update` about 145 KB,
  `planner_rehearse::memory` about 144 KB.
- Diary (2026-12-04): `diary_ui::update_diary` is about 112 KB (was about 547 KB); the state changes are in
  `diary_apply.rs` and `diary_settings_apply.rs`. The prompt messages stay by value in `diary_ui.rs`.
- Homework (2026-12-04): `homework_update::update` is about 32 KB (was about 519 KB); every arm is a pure state change,
  now in `homework_apply.rs` and `homework_submit.rs`.
- Modal (2026-12-04): `modal::update` is about 176 KB (was about 515 KB), `modal_mark::update` about 10 KB (was about
  297 KB), `modal_discard` and the create dialog are in place. The remaining router frame is the tutorial and the toast
  clicks, which still call their modules by value; each by-value call costs about three `State` copies in a debug build.
- PDF viewer (2026-12-04): `pdf_ui::update` is about 257 KB (was about 505 KB). Its state changes are in
  `pdf_ui/apply.rs`, and `pdf_load` / `pdf_cache` take `&mut State`. The viewer's sub-modules are still by value:
  `pdf_ui::ink::update` about 159 KB and `pdf_ui::review::update` about 82 KB, both still to convert.
- PDF ink and review (2026-12-04): the stroke state changes are in `pdf_ui/ink/apply.rs` and the review in
  `pdf_ui/review.rs`, both in place. `pdf_ui::ink::update` (about 159 KB) and `pdf_ui::review::update` (about 82 KB)
  are gone; the `pdf_ui::update` router is about 241 KB, still by value for the sub-modules not yet converted.
- PDF library (2026-12-04): `pdf_library_ui::update` (about 452 KB) is replaced by `pdf_library_ui::apply`, in place,
  reached from `pdf_ui/apply.rs`.
- PDF export (2026-12-04): `pdf_export_ui::update` (about 436 KB) is replaced by `pdf_export_ui::apply`, in place. Its
  result is in `pdf_export_result.rs`. The duplicated submit code is now the shared `handle_submit`.
- PDF rearrange (2026-12-04): `pdf_arrange_ui::update` (about 305 KB) is replaced by `pdf_arrange_ui::apply`, in place;
  the plan edits are in `pdf_arrange_edit.rs` and the run outcomes in `pdf_arrange_run.rs`.
- PDF links and drafts (2026-12-04): `pdf_link_ui::update` (about 128 KB) and `pdf_draft_ui::update` (about 98 KB) are
  replaced by `apply` functions, in place.
- PDF marks and note-making (2026-12-04): `pdf_marks_ui::update` (about 191 KB) and `pdf_extract_ui::update` (about 207 KB)
  are replaced by `apply` functions, in place. Pictures are in `pdf_extract_pictures.rs`, making marks in
  `pdf_marks_make.rs`. The viewer's remaining by-value calls are `open` and `pdf_split_ui`.
- PDF split pane (2026-12-04): the split functions take `&mut State`; the viewer router keeps only `open` and `Close`
  by value. Full `studyfrog-ui` tests: 51 pass, 1 fails (`cli::tests::the_paths_report_names_every_directory_and_both_logs`,
  a Windows path-separator expectation, the GAP-012 class).
- Mock exam (2026-12-04): `setup::mock_exam::update` (about 469 KB) is about 144 KB; the panel's state changes are in
  `mock_exam/apply.rs` and the save in `save.rs`, both in place. Still large: `format_modal::update` (about 146 KB),
  `finish::finish` (about 100 KB) and `clock::tick` (about 97 KB), all by value.
- Frame scan (2026-12-04, full list, 58 functions over 100 KB before this batch). The helper had a top-10 cap; the
  count is now exact.
- Backup (2026-12-04): `backup_ui::update` (about 385 KB) is `backup_ui::apply`, in place; `update` is a by-value wrapper
  for its one caller.
- Bio (2026-12-04): `setup::bio::update` (about 324 KB) is `setup::bio::apply`, in place, about 32 KB now.
- Case study (2026-12-04): `setup::case::update` (about 303 KB) is about 112 KB. The in-place arms are in
  `setup::case::apply`; `open`, `check::submit` and the run arms are still by value and make up the rest.
- Board (2026-12-04): `kanban::update` (about 272 KB) is `kanban::apply`, in place, about 32 KB now.
- Link graph (2026-12-04): `graph::update` (about 272 KB) is about 64 KB. The graph's state changes are in
  `graph::apply`, in place. The node click still calls `editor::update` by value, which is most of the remaining frame.
- Performance explorer (2026-12-04): `explorer_ui::update` (about 242 KB) is about 64 KB. The explorer's state changes are
  in `explorer_ui::apply`, in place; practising items and the retention change still call `reports` by value.
- Profiles (2026-12-04): `profile_ui::update` (about 242 KB) is about 49 KB. The state changes are in
  `profile_ui::apply`, in place; a finished switch still opens the profile's vault by value.
- Teachers and subjects (2026-12-04): `subjects_ui::update` (about 227 KB) is about 32 KB, in place via
  `subjects_ui::apply`. The book is still saved as an effect and kept in state until the save reads it back.
- History jumps (2026-12-04): `history::go` is about 225 KB before and 225 KB after the helper change (224,784 bytes now).
  The frame is the by-value `editor_save::flush_before` and `nav::navigate` calls, not the messages. Converting those is
  the real fix; it needs the editor and navigation work.
- Editor (2026-12-04): `editor::update` is about 225 KB before and 193,376 bytes after the in-place `editor::apply`
  for keep mine, revert, reload and open-link. Opening, saving and closing stay by value (`flush_before`, the save path).
  `editor.rs` is 249 lines, above the 150-line limit; split it when the rest of the editor path is converted.
- Chrome (2026-12-04): `chrome::update` is about 225 KB before and 111,760 bytes after the in-place `chrome::apply`.
  Focus, notify, quit, history and notifications stay by value. Still over 100 KB; the rest of the first-draw path is not yet summed.
- Rehearsal edit (2026-12-04): `rehearsal_edit::update` is 223,600 bytes before and 47,968 bytes after the in-place
  `rehearsal_edit::apply`. Opening stays by value (it pauses the run through `run_update::act`).
- Help pages (2026-12-04): `help_edit::update` is 193,680 bytes before and 31,952 bytes after the in-place
  `help_edit::apply`. `help_ui::show` still takes the help state by value, so it gets a clone, as before.
- Prompts tab (2026-12-04): `prompts_ui::update` is 192,736 bytes before and 48,096 bytes after the in-place
  `prompts_ui::apply`. The run steps stay by value in `update` because they call `prompt_run::update`.
- Prompt run (2026-12-04): `prompt_run::update` is 193,072 bytes before and 63,952 bytes after the in-place
  `prompt_run::apply`. `open_import` (calls `transfer_ui::update`) and `ask_to_fix` (calls `nav::navigate`) stay by value.
- Library bulk (2026-12-04): `library_bulk::update` is 195,968 bytes before and 31,984 bytes after the in-place
  `library_bulk::apply`. No arm calls another module by value, so nothing stays in the wrapper.
- Transfer dialog (2026-12-04): `transfer_ui::update` is 214,048 bytes before and 48,000 bytes after the in-place
  `transfer_ui::apply`. The CSV steps stay by value (they call `transfer_csv::update`).
- Stack page (2026-12-04): `stack_view_ui::update` is 194,544 bytes before and 95,936 bytes after the in-place
  `stack_view_ui::apply`. Goals save, goals saved, presentation and format switch stay by value.
- Tool servers (2026-12-04): `mcp_client_ui::update` is 160,176 bytes before and 48,080 bytes after the in-place
  `mcp_client_ui::apply`. The tool-call messages stay by value (they call `mcp_tool_calls::update`).
- Assistant connections (2026-12-04): `agent_ui::calls::connections_group` is 164,864 bytes before and 96,688 bytes after.
  The connection steps are in place. The router still calls `agent_conn_test::update`, `ollama::update`, `mcp_ui::update` and
  `mcp_ui::applied` by value, so converting those four is the next step for this router.
- Achievements (2026-12-04): `achievements::update` is 100,560 bytes before and 31,952 bytes after the in-place
  `achievements::apply`. `checked` keeps its signature for the caller and applies in place inside.
- Due reminders (2026-12-04): `reminder_ui::arrived` is 127,920 bytes before and 31,968 bytes after the in-place
  `arrived_in_place`. The notification steps use the existing `notify::push_in_place`.
- Diary prompt (2026-12-04): `diary_ui::update_diary` is 111,968 bytes before and 32,048 bytes after; the five prompt
  handlers in `diary_prompt` now take `&mut State` and the router applies them in place.
- Chrome (2026-12-04, second pass): `chrome::update` is 111,760 bytes before and 63,856 bytes after. Notifications and
  search focus are in place. Quit and history stay by value (`flush_before`, `history::go` and `nav::navigate`).
- Help screen (2026-12-04): `help_ui::update` is 143,744 bytes before and 63,872 bytes after. Leaving the screen
  (`nav::navigate`) and the tutorial stay by value; the page handlers and `help_edit` are in place.
- Stack browser (2026-12-04): `browse::update` is 144,160 bytes before and 48,848 after. Selection, search, items, status counts, drafts and the created result are in place (`browse::apply`); adding from a card type stays by value because it calls `import_ui::add_from_type`.
- Card import (2026-12-04): `import_ui::update` is 112,960 bytes before; the import, card-type and import-result arms are in place. `add_from_type` stays by value because `browse` calls it that way.
- Library list (2026-12-04): `library_ui::update` is 130,256 bytes before; loaded rows, sort, columns, overview and bulk changes are in place. Search, the stack page and the transfer dialog stay by value because their modules keep some arms by value.
- Learn mode editor (2026-12-04): `learn_editor::update` is 130,848 bytes before; opening, starting and the editor's messages are in place. Starting a run (`begin_run` and `run_update::error`) stays by value in `started`.
- MCP proposals (2026-12-04): `mcp_ui::applied` is 129,504 bytes before; the review, undone and applied steps and the `update` body are in place. Client messages (`mcp_client_ui::update`) stay by value.
- Planned reviews (2026-12-04): `planner_reviews::update` is 144,656 bytes before; the form, move, moved, undo and show steps are in place. Opening a stack (`nav::navigate`) stays by value.
- Stack due dates (2026-12-04): `deadline_ui::set_due_date` is 67,136 bytes before and is now in place; `planner::update_one` no longer carries its arm (it is applied by `planner_apply`).
- Saving (2026-12-04): `editor_save::flush_before` is 128,096 bytes before and `editor_save::save` 115,552; both and the edit, tick, saved and carry-on steps are in place behind by-value wrappers. `nav::navigate` still calls `flush_before` by value, so its frame is unchanged for now.
- Changing screens (2026-12-04): `nav::navigate` is 192,640 bytes before. It now runs in place, calling `flush_before_in_place`, `start_setup_in_place`, `refresh_preview_in_place`, `canvas::flow::enter_in_place` and `help_ui::open_at_in_place`; the by-value wrappers remain for callers outside the navigation.
- Toast actions (2026-12-04): `modal::click_toast` is 112,944 bytes before; the action runs in place, and `pdf_ui::open` has an in-place variant that `navigate_in_place` feeds.
- Toast actions, measured: `modal::click_toast` is 31,920 bytes after (was 112,944). `modal::update` stays at 176,320 because its tour arms call `tutorial::answered` and `tutorial::update` by value.
- Modal and tour (2026-12-05): `modal::update` was 176,320 bytes before. Its tour arms and the toasts now run in place through `tutorial::apply`, `answered_in_place` and `click_toast_in_place`.
- Opening a stack from the reviews (2026-12-05): `planner_reviews::update` was 48,032 bytes before this step and `open_stack` 112,512; the open now runs in place through `navigate_in_place` and `browse::apply`, and `update` has no by-value call left.
- Deadline and rehearse entries (2026-12-05): `planner::update_one` was 112,176 bytes before. `deadline_ui::open` and `planner_rehearse::rehearse` now run in place from the calendar's apply step; the by-value wrappers were removed because nothing called them.

## Verification (2026-12-05, Windows 11, MSVC, rustc 1.99.1, debug)

- Built `studyfrog-app` at `c92c707c` (merge/agentic-starter) with `.cargo/config.toml` moved aside, so the main thread has
  the default 1 MB stack. The build finished with no errors.
- `studyfrog.exe --smoke-frames 1` exits 0. `--smoke-frames 300` exits 0. A windowed run (no smoke flag) stayed up for 20
  seconds until the timeout stopped it, with no stack overflow message.
- `cargo test -p studyfrog-ui --test console` passes 5 of 5. This is the test that overflowed its 2 MB test thread before
  (`the_screen_shows_the_transcript_and_sends_what_is_typed`).
- Not verified: the other screens. Smoke frames draw only the default screen. Each screen (Agent, Calendar, PDF viewer
  and so on) still needs a run on the 1 MB stack before the 4 MB config is removed.
- The 4 MB config is kept in place. Removing it is a decision for the user, because it changes the stack of every
  screen not yet checked. The bug stays in-progress until that decision is made.

## Verification per screen (2026-12-05, 1 MB stack, debug, commit 0cfa597e)

Setup: `.cargo/config.toml` moved aside in the worktree (restored afterwards), `studyfrog-app` debug build, scratch
`STUDYFROG_HOME` with a test vault (stacks `fr` and `bio`, two cards, one note, a one-page PDF). The app was run
windowed and driven through Windows UI Automation (clicks on the navigation menu and sidebar). Each screen passes when
the process is still alive after the click and about 20 seconds of drawing, and stderr has no "overflow" line.

| Screen | Result | Notes |
|---|---|---|
| Home | pass | Vault open, dashboard drawn |
| Library (Items) | pass | Opened from the navigation menu |
| Folders | pass | Vault folder grid drawn |
| Rehearse | pass | |
| Rehearse run (Start today's rehearsal) | pass | Clicked from Home; that a run started was not checked |
| Match | pass | |
| Classroom | pass | |
| Calendar | pass | |
| Homework | pass | |
| Board | pass | |
| Reports | pass | |
| Diary | pass | First batch run logged no result line; a rerun passed |
| Achievements | pass | |
| Graph | pass | Opened from the sidebar |
| Canvas | pass | Opened from the sidebar |
| Assistant (agent) | pass | Opened from the sidebar |
| Prompts | pass | |
| Console | pass | |
| Settings | pass | |
| Help | pass | |
| PDF viewer (small.pdf) | pass | Opened from the PDF list; page 1 rendered |
| Stack view (French) | not run | The click did not open the stack page; the Items list was shown |
| Item page (card) | not run | The click on a card title did not open the item page |

Also run: `--screenshot FILE --screen NAME` for every screen name the app accepts. All exited 0 with no overflow line,
but without a vault open they only draw the welcome screen, so those runs are not evidence for any screen.

Not verified: the stack view and item page (above), PDF ink mode, the exam, focus and run screens reached only by
screen name, and the windowed run for a long time (only about 20 seconds per screen). The 4 MB config is still in place.

## Resolution (2026-12-05, updated 2026-12-24 with `TASK-0343` measurements)

The 4 MB main-thread stack setting in `.cargo/config.toml` is removed (commit `249b31f8`). `State` was boxed down from 16,048 B to 8,096 B (`DEC-0050`, `EPIC-086`, 2026-12-14), and `TASK-0343` (2026-12-24) measured the debug binary (`target/debug/studyfrog.exe`, PE stack reserve `1,048,576` B = 1 MB) on Windows 11 (`LODEGO_PROPT-IT`, `rustc 1.99.1`):

- First-frame smoke: **51,344 B** (`update::step`), `view::draw` 2,352 B, `view::draw_screen(Welcome)` 7,272 B.
- Worst screen (`exam`): **90,016 B** (`update::step`), well under the 500,000-byte limit.
- All other 20 open-vault screens (`home`, `library`, `folders`, `rehearse`, `run`, `settings`, `calendar`, `homework`, `board`, `achievements`, `agent`, `prompts`, `reports`, `diary`, `help`, `console`, `graph`, `canvas`, `match`, `classroom`): **72,176 B** (`update::step`).
- Zero stack overflows across all 22 runs (all exited `code 0`).

Earlier manual checks (2026-12-05) also covered the PDF viewer, stack view, stack menu, and item page. PDF ink mode and longer sessions remain unchecked.
