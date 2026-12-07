---
id: TASK-0342
type: task
title: "Add a repeatable frame-size script for the studyfrog_ui debug rlib"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: [TASK-0344, TASK-0345, TASK-0346]
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/research/state-size-options.md, docs/decisions/DEC-0050-box-the-largest-state-field-first.md, scripts/planning/planning.py]
commits: []
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-07
updated: 2026-12-07
---

# TASK-0342: Add a repeatable frame-size script for the studyfrog_ui debug rlib

Part of EPIC-086 (make State cheaper to pass by value) and BUG-0064. The research note
(`docs/research/state-size-options.md`) measured every frame with a scratch script that was not committed.
Each later step of EPIC-086 needs the same numbers, so the method must live in the repo.

## Method

Read the prologue of each function in `llvm-objdump -d -C` output of `libstudyfrog_ui.rlib` (debug build). The
frame is the immediate of `subq $N, %rsp`, or of `movl $N, %eax` followed by `subq %rax, %rsp` after `__chkstk`,
read from the first 30 instructions of the function. Objdump is the one shipped with the toolchain
(`llvm-tools`). Standard library only, like `planning.py`.

## Acceptance criteria

- [ ] A script under `scripts/measure/` (name chosen by the implementer) takes the objdump text (or the rlib) and
      prints frame bytes, copy count and the demangled name, one line per function, largest first
- [ ] A regex argument filters names (for example `studyfrog_ui::update::`), so the dispatch path can be printed alone
- [ ] A unit test (`test_*.py`, next to the script) covers the two prologue forms and the `::h<hash>` suffix strip,
      using a small fixture of objdump lines in the `addr<TAB>bytes<TAB>mnemonic operands` format
- [ ] Measurement: on the same Windows machine and toolchain (rustc 1.99.1), the script reports
      `hooks::around` 122,768, `update::step` 13,840 and `update::update` 13,800 bytes (the values in the research
      note), within 1 percent, on the debug rlib built from the same commit. If main has moved, rebuild the note's
      table, not the numbers
- [ ] `python scripts/planning/planning.py check` and `python scripts/source/check_source.py` pass
- [ ] The script is 150 lines or fewer, or it is split

## Notes

The method is a stand-in for a stack measurement: it gives frame reservations, not stack depth (TASK-0343).
