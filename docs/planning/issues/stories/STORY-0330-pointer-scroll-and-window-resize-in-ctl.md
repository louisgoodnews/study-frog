---
id: STORY-0330
type: story
title: "ctl can scroll a widget with the pointer and resize the window while it runs"
status: done
resolution: completed
priority: high
epic: EPIC-064
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0072]
duplicate_of: null
references: [docs/decisions/DEC-0065-items-with-code-on-main-wait-for-owner-screenshots.md, docs/decisions/DEC-0072-preview-button-label-apart-from-tab.md]
commits: []
pull_requests: []
labels: [tooling, ui, control]
created: 2026-12-17
updated: 2026-12-25
---

# STORY-0330: ctl can scroll a widget with the pointer and resize the window while it runs

## User story

As an owner or agent checking the window, I want `studyfrog ctl` to scroll a widget with the pointer and to resize
the running window, so that I can check scrolling panes such as the import Preview (BUG-0072) and capture the same
screens at narrow and desktop widths without a mouse.

## Acceptance criteria

- [x] Given a running window, when `studyfrog ctl ui scroll LABEL down|up [POINTS]` is sent, then the pointer moves to
      the middle of the widget labelled LABEL and the wheel turns, and the scroll area under it moves.
- [x] Given a running window, when `studyfrog ctl ui resize WIDTHxHEIGHT` is sent, then the window takes that size in
      points and the reply names it.
- [x] Given a headless instance, when either command is sent, then it is refused with the reason, as `ui click` is.
- [x] Given a scroll on a widget with no place in the window, when it is sent, then it is refused with that reason.
- [x] Both commands are classed as writes in the policy and listed in `ctl help`.
- [x] Checked in a running window: the import Preview (BUG-0072) scrolls to its last row and back, at 1600x900 and 800x900.

## Resolution

Completed on 2026-12-25. Both `ui scroll <label> down|up [points]` and `ui resize <width>x<height>` are implemented in `control_cmd/ui.rs`, `control_words/ui.rs`, and `control_window/ui/steps.rs` (including leaving maximised state before resizing on Wayland).

Verified on `LODEGO_PROPT-IT` (Windows 11, `target\release\studyfrog.exe --control-stdio`):
- Headless refusal: both `ui scroll "x" down 100` and `ui resize 800x900` return `ok: false` with `"the widget tree is in a window: attach to a running window with studyfrog ctl"`.
- Policy & help: `help` lists both commands with `"class": "write"` and documents the no-place-in-window refusal.
- Running-window import Preview (`BUG-0072`) check at 1600×900 and 800×900 recorded in Notes (2026-12-20).

## Notes

- Resize on 2026-12-20: a window started without `--size` is maximised, and the desktop (Wayland) ignores an inner
  size asked for while it is maximised, so the reply said ok and the window stayed 1920x1048. The resize step now
  leaves the maximised state first (`control_window/ui/steps/resize.rs`) and the screenshot is 800x900 afterwards.
- `ui scroll` on the import Preview (BUG-0072) is verified: `ui scroll "Question 0" down 20000` moves the 200-row list
  to its end (the sample rows and the Import button), and `ui scroll "Question 0" up 20000` returns it to the first row.
  The cause of the "2 widgets show Question 0" error: egui also lists rows scrolled out of view, so one row matched
  twice. The scroll target now counts only widgets inside the window. `ui find` still matches labels only; rows have
  no label, so `find` does not see them, and `scroll` is the command for them.
- Found on the way: in Arabic the accessibility labels are in visual order (the button reads backwards in `ui tree`),
  so `ui click` needs the label as the tree gives it. Not fixed here.

- Scroll uses egui's own input path: `PointerMoved` and `MouseWheel` events are pushed into `egui::Context` input,
  so the scroll area reacts as it does to a mouse. egui 0.37 also has accesskit `ScrollDown`/`ScrollUp` actions
  (`context.rs`), which were not used: whether the preview's scroll area carries that node was not checked.
- `--size WxH` at start already existed (`app/viewport.rs`); this story adds the change while the window runs.
- Buy vs build (P10): egui and accesskit already provide the events and actions, so the code only translates a
  label into a point and an amount.
