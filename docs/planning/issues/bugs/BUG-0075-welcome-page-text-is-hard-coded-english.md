---
id: BUG-0075
type: bug
title: "The welcome page shows English whatever language is chosen"
status: fixed
resolution: fixed
priority: medium
severity: major
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0074]
duplicate_of: null
references: []
commits: [ced07ccf]
pull_requests: []
labels: [ui, i18n, welcome]
created: 2026-12-20
updated: 2026-12-20
---

# BUG-0075: The welcome page shows English whatever language is chosen

## Observed behaviour

With Arabic chosen, the welcome page still says "Welcome to StudyFrog", "Open or create a vault…"
and "Restore from a backup…" in English. Its hover texts are English too.

## Expected behaviour

The page shows its text in the language chosen, as the rest of the app does.

## Cause

`view/welcome.rs` had its strings written in the code instead of the catalogue.

## Resolution

The nine strings are catalogue keys (`welcome-*`) in `locales/en/shell.ftl`, with Arabic drafts in
`locales/ar/shell.ftl`, and are registered in `registry/welcome.rs`. The page reads each one through
the catalogue. The other languages fall back to English until they are translated.
