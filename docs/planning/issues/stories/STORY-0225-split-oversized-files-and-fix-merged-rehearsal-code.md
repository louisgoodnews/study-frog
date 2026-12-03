---
id: STORY-0225
type: story
title: "Split files over 250 lines and fix the rehearsal code hand-merged from the choice branch"
status: done
resolution: completed
priority: medium
epic: EPIC-072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [27a728f6, c71f8459, 01b9a1a3, 56e78ceb, 93750d2c, 36ad7d65]
pull_requests: []
labels: [m14, ui, rehearsal, tooling]
estimate: 3
created: 2026-11-25
updated: 2026-11-27
---

# STORY-0225: Split files over 250 lines and fix the rehearsal code hand-merged from the choice branch

## User story

Move code out of the two large files into well-named modules, remove the unused imports, and check the hand-merged
names against main's layout.

## Acceptance criteria

- [x] exec_run.rs and view/run.rs are at most 250 lines each (103 and 154 lines)
- [x] No unused imports in control_plan/stacks.rs (`cargo check -p studyfrog-ui` reports no warnings)
- [x] Hand-merged rehearsal choice code uses main's names (it compiles against main's layout; no branch-only names remain)
- [x] linecount passes (the gate's line-count step reports no file over 250 lines)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

After the merge run, two files are over the 250-line limit and one control module has unused imports. The rehearsal
choice code (STORY-0222) was adapted by hand to the current message layout and has not been checked by a compiler.

### Design Notes

Behaviour must not change. Keep public function names and the module paths the rest of the code uses, or update their
callers in the same change.

### Dependencies

- The merge of STORY-0223/0224 (branch worktree-agent-ac7e0f138a7daca29) should land first, since it touches the same
  rehearsal code paths.

### Open Questions

- None.
