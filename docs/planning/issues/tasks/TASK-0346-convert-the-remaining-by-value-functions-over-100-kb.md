---
id: TASK-0346
type: task
title: "Convert the remaining by-value functions over 100 KB to in-place updates"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/decisions/DEC-0060-start-task-0346-on-the-linux-frame-sizes.md, docs/research/state-size-options.md, crates/studyfrog-ui/src/update/vault.rs, crates/studyfrog-ui/src/vault_ui.rs, crates/studyfrog-ui/src/editor.rs, crates/studyfrog-ui/src/poll_ui.rs, crates/studyfrog-ui/src/agent_chat.rs, crates/studyfrog-ui/src/agent_run.rs, crates/studyfrog-ui/src/setup/mock_exam.rs, crates/studyfrog-ui/src/setup/case.rs]
commits: [05eed565]
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-07
updated: 2026-12-09
---

# TASK-0346: Convert the remaining by-value functions over 100 KB to in-place updates

After TASK-0344 (four worst-chain frames), ten other functions in `studyfrog_ui` are still over 100 KB in the debug
rlib (research note, TASK-0342 script output). Each is on a message chain, and each reduces the static chain sum
on its own path.

## Functions

| Function | Frame (bytes, 2026-12-07) |
|---|---:|
| `update::vault::tick` | 146,528 |
| `vault_ui::vault_opened` | 138,912 |
| `editor::update` | 134,960 |
| `poll_ui::vault_polled` | 121,760 |
| `agent_chat::send_chat_message` | 120,624 |
| `setup::case::check::submit` | 110,400 |
| `agent_run::send_wiki` | 107,824 |
| `agent_run::chat` | 107,248 |
| `setup::mock_exam::update` | 106,416 |
| `editor::loaded::loaded` | 101,296 |

`hooks::around` is out of scope here; TASK-0345 converts it.

## Acceptance criteria

- [x] Each function above has an in-place path, and its frame (TASK-0342 script) is 10,000 bytes or less
- [x] `cargo test -p studyfrog-ui` passes at least as many tests as before this change
- [x] No function on this list is larger than 10,000 bytes after the change, and no new function is over 100,000
- [x] Each file touched stays at 150 lines or fewer; `editor.rs` is already over the limit and is split as part of
      the editor work
- [x] A changelog line under `## [Unreleased]` names TASK-0346

## Resolution

Delivered in 05eed565 (2026-12-09). The ten by-value functions over 100 KB take `&mut State`, each 8,424 bytes or
less on the Linux debug rlib (DEC-0060); `update::vault::tick` was already 536 bytes. No new function is over
100,000 bytes. `editor.rs` is split. `cargo test -p studyfrog-ui`: 1,257 passed before and after. Measured figures
are in the Notes.

## Notes

Unblocked on 2026-12-09 by DEC-0060: measured with the TASK-0342 script on the Linux debug rlib.

Work one function per commit, in the table's order. Some of these call modules by value (for example
`editor::update` calls `editor_save::flush_before`); convert the callee first where that is the blocker.

### Results (2026-12-09, Linux debug rlib, DEC-0060)

Base 52a03a97; rustc 1.99.1, llvm-objdump LLVM 23.1.5; `scripts/measure/frame_sizes.py`. Bytes:

| Function | Before | After |
|---|---:|---:|
| `update::vault::tick` | 536 (the research note's 146,528 is stale) | 536, no change needed |
| `vault_ui::vault_opened` | 140,344 | 936 |
| `editor::update` | 136,232 | 2,312 |
| `poll_ui::vault_polled` | 122,904 | 2,152 |
| `agent_chat::send_chat_message` | 121,752 | 1,176 |
| `setup::case::check::submit` | 111,384 | 4,200 |
| `agent_run::send_wiki` | 108,808 | 1,688 |
| `agent_run::chat` | 108,248 | 1,096 |
| `setup::mock_exam::update` | 107,416 | 280 |
| `editor::loaded::loaded` | 102,184 | 8,424 |

- The ten take `&mut State`; their by-value wrappers are gone. The group calls to `vault_opened`, `editor::update`
  (browse and editor groups), `vault_polled` and `mock_exam::update` call the in-place functions directly instead of
  `update::bridge::in_place`. The bridge keeps other callers, so it stays (DEC-0059 unchanged).
- No new function is over 100,000 bytes. `agent_run::prepared` grew from 80,920 to 94,328 (it calls `send_wiki`
  through a local adapter). Largest remaining by-value frames: `planner::update_one` 81,080, `vault_ui::started`
  96,456, `agent_types::progress::built` 95,208, `agent_ui::update` 94,680. The bridge instances are about 54,088 each.
- Splits: `editor.rs` (240 lines) into `editor.rs` 111, `editor/build.rs` 47 and `editor/apply.rs` 73;
  `editor_save.rs` (171) to 134 with `flush_before` in `editor_save/flush.rs`. Tests that used the public
  `mock_exam::update` use a by-value helper in `tests/common/mock_exam.rs`.
- One commit for the whole change instead of one per function: the gate must pass before each commit, and one full
  gate run covers all ten.
- Gate: `scripts/check.sh` passed (3,204 workspace tests, 0 failed); `cargo test -p studyfrog-ui` 1,257 passed, 0 failed, as before (TASK-0345).
