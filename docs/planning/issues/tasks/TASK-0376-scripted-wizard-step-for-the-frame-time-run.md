---
id: TASK-0376
type: task
title: "Add a first-run wizard step to the scripted frame-time visit, and correct the script's person-at-the-window note"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0373, TASK-0284, EPIC-067, STORY-0212]
duplicate_of: null
references: [scripts/bench-frame-time.sh, docs/guides/BENCHMARKING.md, docs/decisions/DEC-0053-wizard-downloads-through-the-control-protocol.md]
commits: []
pull_requests: []
labels: [perf, wizard, bench]
created: 2026-12-09
updated: 2026-12-09
---

# TASK-0376: Add a first-run wizard step to the scripted frame-time visit, and correct the script's person-at-the-window note

## Description

TASK-0373 must measure the frame time of the first-run wizard before and after its migration, but
`scripts/bench-frame-time.sh` visits only the rehearsal card, the reports screen and the console (TASK-0284), so it
cannot measure the wizard. The control protocol can now drive the wizard (`wizard start`, `wizard step ...`,
`wizard status`; STORY-0212, DEC-0053), so the visit can include it.

The script's header also says each pass needs a person to close the window by hand. That is out of date: the reference
run recorded in `docs/guides/BENCHMARKING.md` closes the window with `ctl ui click "Exit StudyFrog"`. What a counting
run really needs is the reference machine (`homebox-ref`) and a logged-in desktop session (`DISPLAY=:0`, no headless
capture); it can be started over SSH.

## Definition of done

- [ ] The scripted visit can show the first-run wizard (a fresh app home, or `wizard start`) and steps through its
      screens; `summary.txt` reports a `wizard` screen with median, p95 and worst
- [ ] Each pass closes the window through the control protocol, so a pass runs without a person; the header says what
      a counting run needs (reference machine, logged-in display) and no longer asks for a person
- [ ] A dry run on a non-reference machine shows the wizard rows (numbers marked as not counting)
- [ ] `docs/guides/BENCHMARKING.md` describes the wizard step
- [ ] `scripts/check.sh` passes; CHANGELOG names TASK-0376

## Resolution

When closed: the screens added and a sample summary. When dropped: why.

## Notes

- Found on 2026-12-09 while closing TASK-0373; its frame-time box waits on this task and a run on `homebox-ref`
  (before commit 788a3486, after commit 18c4adc4).
