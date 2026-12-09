---
id: TASK-0346
type: task
title: "Convert the remaining by-value functions over 100 KB to in-place updates"
status: backlog
resolution: null
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/decisions/DEC-0060-start-task-0346-on-the-linux-frame-sizes.md, docs/research/state-size-options.md, crates/studyfrog-ui/src/update/vault.rs, crates/studyfrog-ui/src/vault_ui.rs, crates/studyfrog-ui/src/editor.rs, crates/studyfrog-ui/src/poll_ui.rs, crates/studyfrog-ui/src/agent_chat.rs, crates/studyfrog-ui/src/agent_run.rs, crates/studyfrog-ui/src/setup/mock_exam.rs, crates/studyfrog-ui/src/setup/case.rs]
commits: []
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

- [ ] Each function above has an in-place path, and its frame (TASK-0342 script) is 10,000 bytes or less
- [ ] `cargo test -p studyfrog-ui` passes at least as many tests as before this change
- [ ] No function on this list is larger than 10,000 bytes after the change, and no new function is over 100,000
- [ ] Each file touched stays at 150 lines or fewer; `editor.rs` is already over the limit and is split as part of
      the editor work
- [ ] A changelog line under `## [Unreleased]` names TASK-0346

## Notes

Unblocked on 2026-12-09 by DEC-0060: measured with the TASK-0342 script on the Linux debug rlib.

Work one function per commit, in the table's order. Some of these call modules by value (for example
`editor::update` calls `editor_save::flush_before`); convert the callee first where that is the blocker.
