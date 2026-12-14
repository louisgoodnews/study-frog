---
id: EPIC-086
type: epic
title: "Make State cheaper to pass by value"
status: in-progress
resolution: null
priority: high
milestone: null
blocked_by: []
blocks: [BUG-0064]
relates_to: [BUG-0064, GAP-012]
duplicate_of: null
references: [crates/studyfrog-ui/src/state.rs, crates/studyfrog-ui/src/update.rs, docs/planning/issues/bugs/BUG-0064-windows-debug-build-overflows-the-stack-in-the-first-frame.md, docs/decisions/DEC-0050-box-the-largest-state-field-first.md]
commits: []
pull_requests: []
labels: [windows, ui, perf, architecture]
created: 2026-12-04
updated: 2026-12-14
---

# EPIC-086: Make State cheaper to pass by value

## Summary

The UI state `State` (`crates/studyfrog-ui/src/state.rs`) is about 15.9 KB and has 53 inline fields. Every
update function takes it by value and returns it, and a debug build copies it at each call and each match arm.
The first frame on Windows debug builds therefore overflows the 1 MB main-thread stack (BUG-0064). The
interim fix is a 4 MB stack; this epic removes the cause.

Measured on 2026-12-04: `rehearse` 2752 B, `editor` 1536 B, `agent` 1416 B, `planner` 1360 B, `pdf` 1000 B,
then `reports` 744 B and smaller fields. Boxing only those five saves about 6 KB and needs about 158 call-site
changes, so the design needs a decision before work starts.

## Acceptance criteria

- [ ] A decision record in `docs/decisions/` (DEC-NNNN) chooses the approach, with the measured trade-offs
- [ ] `State` is small enough that the first frame of a debug build runs on the default 1 MB stack on Windows
- [ ] The interim 4 MB stack in `.cargo/config.toml` is removed
- [ ] BUG-0064 is closed with a resolution that cites the measurements
- [ ] Hot paths (update, draw) are measured before and after, per the performance rules

## Progress (2026-12-07)

Step 1 of DEC-0050 (proposed, for owner review): `State.rehearse` is boxed (`Box<Rehearse>`, 2800 B to 8 B). The
probe measured `State` at 16048 B before; the arithmetic gives 13256 B after (about 13.2 KB). Measured on the Windows
development machine, not homebox-ref. Behaviour is unchanged. Fields `editor`, `agent`, `planner` and `pdf` remain
for later steps, and the stack criterion is not met yet, so the epic stays open.

## Progress (2026-12-14)

DEC-0050 step 2: `State.editor`, `State.planner`, `State.agent` and `State.pdf` are boxed (`Option<Box<Editor>>`,
`Box<Planner>`, `Box<AgentState>`, `Option<Box<PdfView>>`). The UI crate's 1,268 tests pass and `scripts/check.sh`
passes on branch `claude/great-pascal-02l86a-epic086`. The `State` size and the stack criterion are not re-measured
yet, so the epic stays open.

Re-measured on 2026-12-14 with a temporary probe (`size_of_val` of `State::default()`, debug test profile, Linux,
`cargo test -p studyfrog-ui`, probe deleted before commit): `State` is 8096 B, down from 13248 B after step 1 and 16048 B
before. Every boxed field is 8 B; `reports` 744 B, `library` 624 B and `diary` 608 B are the largest unboxed fields. The
Windows debug stack run (BUG-0064's check) and the hot-path timings are not done, so the epic stays open.

## Resolution

When closed: what was delivered. When dropped: why the work is no longer wanted.

## Notes

Options to weigh in the decision record:

1. Box the large sub-states and keep the by-value update signatures (broad mechanical change).
2. Pass `&mut State` into update functions instead of moving and returning it (changes every update signature).
3. Split `State` into sub-states that each update function touches, so a call copies only what it uses.

The 23-group split of `update()` in the working tree does not fix the overflow (group 6 still overflows) and is
not part of this epic's approach.
