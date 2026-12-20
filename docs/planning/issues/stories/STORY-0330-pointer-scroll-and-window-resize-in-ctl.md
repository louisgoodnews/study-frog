---
id: STORY-0330
type: story
title: "ctl can scroll a widget with the pointer and resize the window while it runs"
status: in-progress
resolution: null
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
updated: 2026-12-17
---

# STORY-0330: ctl can scroll a widget with the pointer and resize the window while it runs

## User story

As an owner or agent checking the window, I want `studyfrog ctl` to scroll a widget with the pointer and to resize
the running window, so that I can check scrolling panes such as the import Preview (BUG-0072) and capture the same
screens at narrow and desktop widths without a mouse.

## Acceptance criteria

- [ ] Given a running window, when `studyfrog ctl ui scroll LABEL down|up [POINTS]` is sent, then the pointer moves to
      the middle of the widget labelled LABEL and the wheel turns, and the scroll area under it moves.
- [ ] Given a running window, when `studyfrog ctl ui resize WIDTHxHEIGHT` is sent, then the window takes that size in
      points and the reply names it.
- [ ] Given a headless instance, when either command is sent, then it is refused with the reason, as `ui click` is.
- [ ] Given a scroll on a widget with no place in the window, when it is sent, then it is refused with that reason.
- [ ] Both commands are classed as writes in the policy and listed in `ctl help`.
- [ ] Checked in a running window: the import Preview (BUG-0072) scrolls to its last row and back, at 1600x900 and 800x900.

## Resolution

In progress. The commands are in `control_cmd/ui.rs`, `control_words/ui.rs`, `control_window/ui/steps.rs` and the
policy. Scroll injects a pointer move and a wheel event for the next frames; resize sends the viewport size command.

## Notes

- Checked on 2026-12-20 in a running window: `ui resize 800x900` answers `{"size":[800,900]}`, but a screenshot
  taken after it is still 1920x1048. The reply is sent before the window changes, or the size is ignored (for example
  while the window is maximised). Not yet found which. `ui scroll` was not checked: the welcome page has nothing to
  scroll, and the import Preview (BUG-0072) needs a vault and an import.

- Scroll uses egui's own input path: `PointerMoved` and `MouseWheel` events are pushed into `egui::Context` input,
  so the scroll area reacts as it does to a mouse. egui 0.37 also has accesskit `ScrollDown`/`ScrollUp` actions
  (`context.rs`), which were not used: whether the preview's scroll area carries that node was not checked.
- `--size WxH` at start already existed (`app/viewport.rs`); this story adds the change while the window runs.
- Buy vs build (P10): egui and accesskit already provide the events and actions, so the code only translates a
  label into a point and an amount.
