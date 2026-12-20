# DEC-0116: Three stacked PRs make main build and the local gate pass

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** PR #42 (build fix); TASK-0370, STORY-0327, STORY-0330, TASK-0329, TASK-0332 (branches built on the base)
- **ADR:** none.

## Decision

1. **PR 1, build and gate hygiene (base: main):** the compile fixes from `fix/main-build-break` (b038325b), a formatting-only commit for `crates/studyfrog-core/src/prompt_graph/fault_key.rs`, the `scripts/check.sh` interpreter-lookup change, and the glyph harness allowance (DEC-0119).
2. **PR 2, service fix (base: PR 1):** the edited-picture naming fix (`0e093c41`, service part only). It is the only behaviour change in this set and needs its own review.
3. **PR 3, prompt-edit test expectations (base: PR 1):** commit `a50b4867`, kept separate so a reviewer can check that the tests were wrong and the code was not (DEC-0120).
4. After PR 1 lands, the task branches are rebased onto main and the duplicated hunks (`prompt_graph.rs`, `connect.rs`, `crop_view.rs`, `controls.rs`, `modal.rs`) are dropped.
5. The `controls.rs` rename of `wants_keyboard_input` to `egui_wants_keyboard_input` changes behaviour: any focused widget now suppresses Delete and Ctrl+Z. The key tests must run before PR 1 merges.

## Consequences

PRs 2 and 3 are independent of each other. The `check.sh` macOS failure has not been reproduced with `bash -n`; its cause must be confirmed before PR 1 claims a fix for it.
