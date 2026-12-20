---
id: BUG-0073
type: bug
title: "ctl nav to a vault screen answers ok when no vault is open"
status: fixed
resolution: fixed
priority: medium
severity: minor
story: STORY-0124
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [88f9a88d]
pull_requests: []
labels: [control, ctl, navigation]
created: 2026-12-20
updated: 2026-12-20
---

# BUG-0073: ctl nav to a vault screen answers ok when no vault is open

## Observed behaviour

With no vault open, `studyfrog ctl nav home` answers `ok`, but the window stays on its
current screen. The window did repaint for other commands, so it looked as if the live window
had stopped answering. The screen change had in fact been refused by the navigation rule, which
allows only Welcome and Help without a vault.

## Expected behaviour

A navigation that is refused answers with an error that says why, for example
`the Home screen needs an open vault`.

## Steps to reproduce

1. Start StudyFrog with an empty home (no vault open, the Welcome screen showing).
2. Run `studyfrog ctl nav home`.
3. The answer is `ok`, and `ctl state` still reports `welcome`.

## Notes

The repaint itself works: screens, the toast and the right-to-left mirror all redraw after a
command. The stale-looking window came from a scratch instance that had been started from an older
binary, and from this refusal.

## Resolution

The plan for `nav` now returns the refusal, using the same rule as the navigation itself
(`nav::refusal`). `tests/control_nav_vault.rs` covers the refusal and the two screens that open
without a vault.
