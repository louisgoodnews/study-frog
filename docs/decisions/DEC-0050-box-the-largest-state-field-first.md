# DEC-0050: Shrink State by boxing its largest fields, one measured step at a time

- **Status:** accepted (owner delegation, 2026-12-21), with the change in Decision: steps 1 and 2 done; the step list ends there; EPIC-086 stays open.
- **Date:** 2026-12-07
- **Decided by:** the agent working EPIC-086, for owner review
- **Research:** BUG-0064 (debug build overflows the 1 MB main-thread stack), TASK-0335 (in-place state updates)
- **Items affected:** EPIC-086, BUG-0064
- **ADR:** none (this changes a struct's field types, not the architecture; option 2 or 3 of EPIC-086 would need an ADR)

## Question

`State` (`crates/studyfrog-ui/src/state.rs`) is passed by value to every update function. Which change makes it cheaper to
pass, and how far should it go before the stack overflow in BUG-0064 is judged fixed?

## Measurements

Measured 2026-12-07 on the Windows development machine (not homebox-ref), `size_of_val` of each field of `State::default()`,
debug test profile, `cargo test -p studyfrog-ui`:

| Field | Bytes |
|---|---:|
| `State` (total) | 16048 |
| `rehearse` (`Rehearse`) | 2800 |
| `editor` (`Option<Editor>`) | 1536 |
| `agent` (`AgentState`) | 1416 |
| `planner` (`Planner`) | 1360 |
| `pdf` (`Option<PdfView>`) | 1000 |
| `reports` (`Option<ReportBundle>`) | 744 |
| `diary` | 608 |
| `library` | 624 |

The five largest fields total 8112 B, half of `State`. Every other field is under 800 B. Each update call moves the whole
16 KB value in and out, so the copy cost scales with `State` size. A timing benchmark of the copy was not run: the
frame-time scripts need the release build on a quiet machine, and the Windows build is contended by other sessions.
The size is the measurement recorded here; the stack effect is judged by the Windows debug run that BUG-0064 uses.

## Decision

1. Box the largest field first. `State.rehearse` becomes `Box<Rehearse>` (2800 B to 8 B). It is constructed in about
   a dozen places, all in struct-update form, so the change is mechanical and keeps every update signature.
2. Box the next fields (`editor`, `agent`, `planner`, `pdf`) in later steps, each measured with the same probe and each
   with its own changelog line. The owner decides whether the stack is then safe enough to drop the interim 4 MB stack.
3. Do not change the update signatures (`State -> State`) in this step. That is TASK-0335's job, and changing the
   signatures now would collide with its work.

## Consequences

- Behaviour is unchanged: the boxed value is the same `Rehearse`, only on the heap.
- Reads through the field work by auto-deref. Struct-update expressions need `(*state.rehearse).clone()`. Moving the field
  out needs `*`.
- The total size after step 1 is measured on main at 13248 B (`size_of::<State>()`, debug test profile, 2026-12-07);
  the probe arithmetic gave 13256 B, 8 B off. Field sizes and frame sizes are in `docs/research/state-size-options.md`.
- A by-value call moves the whole `State` in and out in a debug build, so copy cost scales with `State` size. That is
  not timed here, and the release cost is not measured.
- This step alone does not meet EPIC-086's stack criterion. The epic stays open.

## Options considered

1. Box the large fields and keep the by-value signatures. Chosen: small, measurable, reversible per field.
   Research note (2026-12-07): boxing the five largest remaining fields saves about 6 KB (13.2 KB to about 7.2 KB,
   by arithmetic), but no frame-size gain was measured. Frames are dominated by by-value bodies and the dispatch spine
   (in-place bodies measure 0.8 to 7.7 KB), so option 2 is the better route for the stack.
2. Pass `&mut State` into update functions. Changes every update signature; this is TASK-0335's approach, already partly on main.
3. Split `State` into sub-states per update function. Largest change; needs its own ADR and a design pass.
