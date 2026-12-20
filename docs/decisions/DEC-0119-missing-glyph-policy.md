# DEC-0119: Test harnesses tolerate a missing glyph; the app keeps Tofu; no font for the warning sign

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** STORY-0327, DEC-0082, commit 51b86416
- **ADR:** none.

## Decision

1. The app keeps egui's default `Tofu` policy. Nothing in `crates/` sets the missing-glyph policy.
2. The UI test harnesses call `allow_missing_glyphs()` through one shared helper, so no new test can forget the call. `script_fonts.rs` keeps the default `Panic` policy, because it is the check that a missing script font fails.
3. No font with U+26A0 is bundled. Egui's own fallback fonts already cover it.
4. This reverses DEC-0082 for icon glyphs only. DEC-0082 still governs text glyphs.
5. Before PR 1 merges, the source of the warning glyph in the test runs must be traced. The research found that the app's picture path catches load failure, so a user should not see it.

## Consequences

The shared helper is not yet written; 21 harnesses carry the call directly on `51b86416`. The trash accessibility audit (STORY-0327) must be re-diagnosed with its real assertion before its fix is chosen.
