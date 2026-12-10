# DEC-0059: Bridge the by-value updates in the dispatch spine, and keep update::update's signature

- **Status:** accepted
- **Date:** 2026-12-09
- **Decided by:** the coordinator's brief for TASK-0345 (the implementation choice, not an owner decision).
- **Items affected:** TASK-0345, TASK-0346, EPIC-086, BUG-0064
- **ADR:** none.

## Question

TASK-0345 changes `hooks::around`, `update::step` and the `Group` type to take `&mut State`. Most group callees
still take `State` by value (TASK-0346 is not done). How are they called, and does `update::update` change?

## Decision

1. Each group arm calls its by-value callee through `update::bridge::in_place`: it moves the state out with
   `std::mem::take` (`State` derives `Default`), calls the callee, and stores the returned state back. The callee
   is not changed here.
2. `update::update` keeps `(State, Msg) -> (State, Vec<Effect>)`; it wraps `hooks::around` with a local `mut` state.
   No app caller changes.

## Consequences

- The groups and `hooks::around` drop to 552 to 1,912 bytes of frame. Each bridged arm adds one `in_place` instance
  (53,624 bytes in a debug build) and a closure to the chain until its callee takes `&mut State`, when the bridge
  goes away (TASK-0346).
- `take` leaves a default `State` in place during the callee; a panic in the callee leaves that default behind, as a
  panic in the by-value code did with the moved value.
- Measured on the Linux debug rlib (DEC-0058). Table and chain sums are in TASK-0345's Notes.
- **2026-12-09, TASK-0378:** eight bridge instances were removed, where their callee became in place: `Msg::Plan` (`planner::update`, families_e), `Msg::Case` (`setup::case::update`, families_a), `Msg::Profile` and `Msg::Agent` (families_b), and the four vault arms `Started`, `VaultFolderPicked(Some)`, `OpenVaultClicked` and `OpenRecent` (update/vault.rs). The rehearsal group keeps its bridges: `setup::update`, `run_update`, the choice, speech and read-aloud updates are still by value and were not in TASK-0378.
- **2026-12-10, TASK-0380:** the five rehearsal bridge calls in `update/rehearsal.rs` were removed: `setup::update`, `run_update::update`, `run_update::choice::update`, `speech_choice::ptt::update` and `speech_choice::read_aloud::update` take `&mut State`. `speech_choice::set` (called from `update/vault.rs`, which lost its bridge too) and `home_ui`'s start of a run were converted with them. The bridge is kept for the other groups.
- **2026-12-10, TASK-0381:** the nine bridge calls in `update/vault.rs` were removed (the vault and settings groups), and the one `import_ui::update` call in `update/import.rs` with them. The callees take `&mut State`. The bridge is kept for the families, browse and import groups (TASK-0382).
- **2026-12-10, TASK-0382:** the last 40 bridge calls are gone (the families, browse and import groups). Every callee takes `&mut State`, so `update/bridge.rs` (`in_place`) and its docs page were deleted: the bridge no longer exists. Decision 1 above is superseded by this note.
