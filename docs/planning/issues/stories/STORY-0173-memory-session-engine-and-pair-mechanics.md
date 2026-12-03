---
id: STORY-0173
type: story
title: "Memory Session Engine, Card Deck Pairing, and Flip-State Transitions"
status: done
resolution: completed
priority: medium
epic: EPIC-059
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [8874eaa7]
pull_requests: []
labels: [m14, rehearse]
estimate: 3
created: 2026-11-18
updated: 2026-11-21
---

# STORY-0173: Memory Session Engine, Card Deck Pairing, and Flip-State Transitions

## User story

Develop the core domain model and state machine for Memory Mode:
- Define `TileRole` (`Front`, `Back`), `FlipState` (`FaceDown`, `FaceUp`, `MismatchWait`, `Matched`), and `MemoryTile`.
- Implement `memory_session_new` taking flashcard pairs, deck slice sizing (e.g., 6, 8, or 12 pairs), random seed, and countdown/stopwatch configuration.
- Implement `flip_tile` state transitions:
  - Turn 1: Reveal first tile.
  - Turn 2: Reveal second tile, evaluate pair identity, increment move count, update streak, and trigger either `Matched` or `MismatchWait`.
- Implement `tick_memory_timer` to advance elapsed time, handle mismatch reveal expirations (flipping back to `FaceDown`), and detect completion or timeout.

## Acceptance criteria

- [x] Pure domain state machine in crates/studyfrog-rehearsal modeling MemoryTile, TileFlipState, and MemorySession
- [x] Card deck pair generation extracting front and back into distinct tiles with unique pair IDs and deterministic shuffling
- [x] Two-turn flip logic resolving match vs mismatch with configurable display delay and move counters

## Resolution

### Implementation (2026-11-21)

`studyfrog-rehearsal::memory` (session, flips, timer) and `studyfrog-rehearsal::memory_deck` (pairing, seeded SplitMix64 shuffle). Pair ids are the card's position in the deck. Tests: `tests/memory.rs`. The grid UI and time-attack launch are STORY-0174 and STORY-0175.

## Notes

### Context

Memory rehearsal requires a deterministic, pure state machine that converts flashcards into pairs of face-down tiles, tracks user flips, detects matches, and enforces delay timers on mismatches.

### Design Notes

Keep all operations free functions with zero inherent `impl` blocks (Invariant P1). Cover pairing, shuffling, flip sequence, mismatch timers, and completion edge cases with comprehensive unit tests.

### Dependencies

EPIC-059
