---
id: TASK-0327
type: task
title: "Errors should show an error toast notification"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [133d7aebe5398e9e599e532992aeafc364a9a914]
pull_requests: []
labels: [ui, errors]
created: 2026-12-04
updated: 2026-12-10
---

# TASK-0327: Errors should show an error toast notification

## Description

Errors (for example the 'no randomness available' failure) are currently shown only as a red line in the
status bar or inside a dialog. Each error should also trigger an error toast notification, so the user sees it
even when the status bar or dialog is out of view.

## Definition of done

- [x] Errors raise an error toast with the message and a dismiss action
- [x] Unit tests cover the error-to-toast path
- [x] `scripts/check.sh` passes

## Resolution

Delivered in 133d7aeb: each error on screen (status-bar line, Create and PDF export dialog errors) raises an error toast with the message and a dismiss action, through `hooks/errors.rs` and the existing toast list. Tests: `tests/error_toast.rs`. studyfrog-ui: 1,261 passed, 0 failed (1,257 before). Gate: `scripts/check.sh` passed. Not covered: inline page errors outside those dialogs (about 40 `error` fields), and an identical error that stays on screen raises no second toast.

## Notes

- Error path before the change: the red status-bar line is `state.notice` with `NoticeKind::Error`; about 98
  call sites set it directly. Dialog errors are `error` fields: `CreateForm.error` (the 'no randomness available'
  case, from `studyfrog-service` `create.rs`, arrives as `ModalMsg::Created(Err)`) and `PdfExportState.error`.
  The existing toast machinery is `state.toasts` (`modal_types::Toast`, drawn by `view/toast.rs`).
- Change: `hooks/errors.rs` compares the error on screen before and after each update inside `hooks::around`,
  and pushes an error toast (title "Error", detail the text, `ToastAction::Dismiss`, no expiry) for each channel
  whose text is new. No second toast system; no change to the status bar or the dialogs.
- Limits: an identical error that stays on screen raises no second toast. Errors shown inline on pages (about
  40 other `error` fields) are not covered; only the status bar and the Create and PDF export dialogs are.
- Build vs buy: not applicable; no crate was considered.
