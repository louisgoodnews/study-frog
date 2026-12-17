# DEC-0072: The Preview tab gets an accessible name of its own, not the button

- **Status:** accepted
- **Date:** 2026-12-16
- **Decided by:** agent, under the BUG-0072 task
- **Items affected:** BUG-0072
- **ADR:** none

## Question

In the import dialog's Source pane, the Preview tab and the Preview button both read "Preview", so
`studyfrog ctl ui click Preview` refuses the ambiguous label and the preview cannot be opened through ctl.
Which one should change, and how?

## Decision

Keep the visible text of both. Give the tab the accessible name `Preview pane` with `widget_info`, as other
widgets in the crate already do. The button alone is then labelled `Preview`.

Rejected: renaming the visible button text (for example "Preview file"), because it changes what a person
sees and the test strings. Also rejected: a hover-only or invisible suffix on the tab's text, because egui
reads the accessible name from the widget info, not from hover text.

## Consequences

- `ctl ui click Preview` reaches the button; `ctl ui find Preview` lists one match.
- A screen reader announces the tab as "Preview pane".
- Test `crates/studyfrog-ui/tests/transfer_preview_label_ui.rs` checks the single label.
