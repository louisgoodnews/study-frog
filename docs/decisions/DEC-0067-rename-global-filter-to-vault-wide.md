# DEC-0067: Rename the "Global" achievements filter to "Vault-wide"

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** owner, from the research result of AGT-112 (STORY-0319)
- **Items affected:** STORY-0319
- **ADR:** none

## Question

The Achievements filter tabs are "All", "Global" and one tab per stack. "Global" is opaque: it means the achievements
that are not in any stack. Options: rename it "Vault-wide" (label and hover only), add a caption under the pills, both,
or "Not in a stack".

## Decision

Rename the "Global" tab to "Vault-wide". Its hover text becomes "Shows the achievements of the vault as a whole."
The `Filter` enum, the filter logic and the `achievements filter global` control word stay as they are.

## Consequences

- The Achievements screen has no caption. Add one only if the owner still finds "All" unclear after the rename.
- `crates/studyfrog-ui/tests/achievements_filter_ui.rs` clicks the label, so its two references change to "Vault-wide".
- The screen still uses literal strings, not Fluent keys. A key migration waits for EPIC-087.
