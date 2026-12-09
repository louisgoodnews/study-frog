---
id: TASK-0376
type: task
title: "Add a first-run wizard step to the scripted frame-time visit, and correct the script's person-at-the-window note"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0373, TASK-0284, EPIC-067, STORY-0212]
duplicate_of: null
references: [scripts/bench-frame-time.sh, docs/guides/BENCHMARKING.md, docs/decisions/DEC-0053-wizard-downloads-through-the-control-protocol.md]
commits: [1a656b95]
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

- [x] The scripted visit can show the first-run wizard (a fresh app home, or `wizard start`) and steps through its
      screens; `summary.txt` reports a `wizard` screen with median, p95 and worst
- [x] Each pass closes the window through the control protocol, so a pass runs without a person; the header says what
      a counting run needs (reference machine, logged-in display) and no longer asks for a person
- [x] A dry run on a non-reference machine shows the wizard rows (numbers marked as not counting)
- [x] `docs/guides/BENCHMARKING.md` describes the wizard step
- [x] `scripts/check.sh` passes; CHANGELOG names TASK-0376

## Resolution

Completed on 2026-12-09.

- **Screens added:** a `wizard` visit in each pass, after the vault opens and before the rehearsal visit:
  `wizard start`, `wizard status`, `wizard step goto` to `local_model`, `remote_provider`, `minilm` and `summary`
  (one step back between them), then `wizard finish`. It moves only between steps: no download starts from it (DEC-0053).
- **Labelling:** the wizard covers the central panel rather than being a screen of its own, so the frame capture
  filed its frames under the screen beneath. `control_state::capture_screen` now files a frame as `wizard` while
  `state.wizard.open` is set (`crates/studyfrog-ui/src/app.rs`, tests in `crates/studyfrog-ui/tests/frame_capture_screen.rs`).
  The control protocol's `state` output is unchanged.
- **Closing:** each pass ends with `ctl ui click "Exit StudyFrog"`; the script then waits for the normal exit that
  writes the frames file. No person is asked for.
- **Counting runs:** the script header and `docs/guides/BENCHMARKING.md` now say what a counting run needs: `homebox-ref`,
  a logged-in display (`DISPLAY=:0`, startable over SSH), a pre-warmed app home and a release binary of the commit under test.
- **Sample summary (dry run, `FRAME_TIME_MACHINE=dev-not-reference`, debug build, one pass; not counting):**

  ```
    pass screen        frames   median_us    p95_us    rank   worst_us
    1    wizard            40        7192     36129      38     149149
    1    rehearse          18        5674     28875      18      28875
    1    reports           61        4698     18866      58      20999
    1    console           11        4640     87716      11      87716
  ```

## Notes

- Found on 2026-12-09 while closing TASK-0373; its frame-time box waits on this task and a run on `homebox-ref`
  (before commit 788a3486, after commit 18c4adc4).
- Dry run (2026-12-09, not counting): `scripts/bench-frame-time.sh` with `STUDYFROG_BIN=target/debug/studyfrog`,
  `STUDYFROG_HOME` a fresh scratch home (so the first-boot wizard appears), one pass, a 2-note scratch vault. The window
  closed by itself (`ui_click` ok), `steps.csv` has no refused step, and the wizard steps all answered `ok=1`.
  The machine identity reports the CPU model `Intel(R) Core(TM) i5-10210U CPU @ 1.60GHz`, the same model as the
  reference machine; the label stays `dev-not-reference` as the dry run requires, and the owner should confirm it is not `homebox-ref`.
- A binary built before this change files the wizard's frames under the screen beneath, so an older commit has no `wizard`
  row. TASK-0373's measurement therefore builds both commits with the label change applied (see TASK-0373, Notes).
- Socket path: `ctl` and the app need `<home>/run/control.sock` under 108 bytes; a long absolute scratch home fails
  with "path must be shorter than SUN_LEN". Use a short `STUDYFROG_HOME` (for example a relative one from the scratch folder).
