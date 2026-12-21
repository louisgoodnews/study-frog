# DEC-0133: The project is licensed under GPL-3.0 or later

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner
- **Research:** none; the owner set the licence, and DEC-0126 settled the eSpeak-ng data as GPL-3.0 or later
- **Items affected:** `Cargo.toml` (workspace licence), `README.md`, `LICENSE`
- **ADR:** none

## Question

Under which licence is StudyFrog published? The project was MIT OR Apache-2.0.

## Decision

1. The project is licensed under GPL-3.0-or-later. `Cargo.toml` sets `license = "GPL-3.0-or-later"` for every crate.
2. `LICENSE` holds the GNU GPL version 3 text. `LICENSE-MIT` and `LICENSE-APACHE` are removed.
3. The README states the licence and links `LICENSE`.
4. Third-party components keep their own licences, as listed in `ATTRIBUTIONS.md`.

## Consequences

- Distributing StudyFrog binaries carries GPL-3.0 obligations: source must be offered, and the licence must travel with
  the binary. This also matches the eSpeak-ng data licence (DEC-0126).
- Existing dependencies under MIT or Apache-2.0 are compatible with GPL-3.0, so no dependency change is needed.
- Earlier contributions were made under MIT OR Apache-2.0. Relicensing them to GPL-3.0 needs each contributor's
  agreement, or the owner's confirmation that the project has no outside contributors. This is open for the owner.
