# ADR 0019: The UI depends on the translation catalogue, and reads the OS locale through sys-locale

- Status: **Accepted** (2026-12-20, DEC-0123; proposed 2026-12-09)
- Date: 2026-12-09
- Related: TASK-0371, TASK-0370, EPIC-087, DEC-0052, DEC-0054, ADR 0001, ADR 0018, P8, P9, P10
- Decision record: `docs/decisions/DEC-0054-os-locale-from-sys-locale.md`

## Context

DEC-0052 requires every user-visible string to come from a catalogue and makes `studyfrog-i18n` the lookup crate that every
text-producing crate depends on. ADR 0001 keeps dependencies in one direction: `app -> ui -> domain crates -> core`, and
`scripts/check-deps.sh` enforces it. `studyfrog-i18n` has no `studyfrog-*` dependency, so it is a leaf that the UI may use.
The `language` setting needs the operating system's locale, which means a platform call; the workspace forbids `unsafe`
(P9), so the call must come from a dependency.

## Decision

1. **New edge.** `studyfrog-ui` depends on `studyfrog-i18n`. The `[ui]` list in `scripts/check-deps.sh` gains `i18n`.
   `studyfrog-i18n` keeps no `studyfrog-*` dependency, and `studyfrog-config` does not depend on it.
2. **Locale reader.** `studyfrog-ui` depends on `sys-locale` 0.3.2 and calls it once at start-up. No other crate reads the
   OS locale. The choice and its comparison are in DEC-0054.
3. **Catalogue state.** The catalogue lives in the UI state (`model::ui_language`). It is built from the setting and the OS
   locale once a frame, only when either changed. It is not `Send`, so it stays on the UI thread (DEC-0052, point 2).
4. **Check script.** `scripts/check-deps.sh` reads crate names with digits (`[a-z0-9]+`). Before this, `studyfrog-i18n`
   would have been read as `studyfrog-i`.

## Consequences

- Easier: every text-producing crate can use one lookup, and the picker can list whatever the catalogue table holds.
- Harder: the UI now depends on a second leaf crate; a catalogue error at build time falls back to English, and a missing
  English source is an error the tests catch.
- Not decided: whether the core and service crates return typed messages for the UI to format (DEC-0052, point 2). That is
  TASK-0372's question, not this one.
- Reversal cost is low: the edge is one line in the manifest and one line in the check script.
