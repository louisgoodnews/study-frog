# DEC-0114: A saved graph stores node positions

- **Status:** accepted (2026-12-20), by the owner: "the saved graph should store node positions".
- **Date:** 2026-12-20
- **Decided by:** the owner. Recorded by the coordinator.
- **Items affected:** EPIC-095 (slices 4 and 6), DEC-0113 (positions were view state; this supersedes that part)
- **ADR:** none.

## Decision

A saved prompt graph stores each node's position, in whole world units, in its TOML node entry. The position is optional: a node without one is placed by the layout.

## Consequences

- The TOML node format changes (new optional position fields). Graphs saved before this change still load.
- Moving a node in the Builder changes the saved graph's positions when it is saved.
- DEC-0113's note that positions are lost on reload no longer holds once this is built.
