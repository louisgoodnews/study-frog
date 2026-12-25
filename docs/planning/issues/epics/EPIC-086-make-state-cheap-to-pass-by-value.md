---
id: EPIC-086
type: epic
title: "Make State cheaper to pass by value"
status: done
resolution: completed
priority: high
milestone: null
blocked_by: []
blocks: [BUG-0064]
relates_to: [BUG-0064, GAP-012]
duplicate_of: null
references: [crates/studyfrog-ui/src/state.rs, crates/studyfrog-ui/src/update.rs, docs/planning/issues/bugs/BUG-0064-windows-debug-build-overflows-the-stack-in-the-first-frame.md, docs/decisions/DEC-0050-box-the-largest-state-field-first.md]
commits: []
pull_requests: []
labels: [windows, ui, perf, architecture]
created: 2026-12-04
updated: 2026-12-25
---

# EPIC-086: Make State cheaper to pass by value

## Summary

The UI state `State` (`crates/studyfrog-ui/src/state.rs`) is about 15.9 KB and has 53 inline fields. Every
update function takes it by value and returns it, and a debug build copies it at each call and each match arm.
The first frame on Windows debug builds therefore overflows the 1 MB main-thread stack (BUG-0064). The
interim fix is a 4 MB stack; this epic removes the cause.

Measured on 2026-12-04: `rehearse` 2752 B, `editor` 1536 B, `agent` 1416 B, `planner` 1360 B, `pdf` 1000 B,
then `reports` 744 B and smaller fields. Boxing only those five saves about 6 KB and needs about 158 call-site
changes, so the design needs a decision before work starts.

## Acceptance criteria

- [x] A decision record in `docs/decisions/` (DEC-NNNN) chooses the approach, with the measured trade-offs
- [x] `State` is small enough that the first frame of a debug build runs on the default 1 MB stack on Windows (`TASK-0343`, 2026-12-24: first-frame smoke 51,344 B, worst screen `exam` 90,016 B, zero overflows across 22 runs)
- [x] The interim 4 MB stack in `.cargo/config.toml` is removed (`249b31f8`)
- [x] BUG-0064 is closed with a resolution that cites the measurements (updated 2026-12-24 to cite `DEC-0050` boxing sizes and `TASK-0343` stack depths)
- [x] Hot paths (update, draw) are measured before and after, per the performance rules (`TASK-0342` before/after frame sizes + 2026-12-25 release `--frame-times` capture on `LODEGO_PROPT-IT`)

## Progress (2026-12-07)

Step 1 of DEC-0050 (proposed, for owner review): `State.rehearse` is boxed (`Box<Rehearse>`, 2800 B to 8 B). The
probe measured `State` at 16048 B before; the arithmetic gives 13256 B after (about 13.2 KB). Measured on the Windows
development machine, not homebox-ref. Behaviour is unchanged. Fields `editor`, `agent`, `planner` and `pdf` remain
for later steps, and the stack criterion is not met yet, so the epic stays open.

## Progress (2026-12-14)

DEC-0050 step 2: `State.editor`, `State.planner`, `State.agent` and `State.pdf` are boxed (`Option<Box<Editor>>`,
`Box<Planner>`, `Box<AgentState>`, `Option<Box<PdfView>>`). The UI crate's 1,268 tests pass and `scripts/check.sh`
passes on branch `claude/great-pascal-02l86a-epic086`. The `State` size and the stack criterion are not re-measured
yet, so the epic stays open.

Re-measured on 2026-12-14 with a temporary probe (`size_of_val` of `State::default()`, debug test profile, Linux,
`cargo test -p studyfrog-ui`, probe deleted before commit): `State` is 8096 B, down from 13248 B after step 1 and 16048 B
before. Every boxed field is 8 B; `reports` 744 B, `library` 624 B and `diary` 608 B are the largest unboxed fields. The
Windows debug stack run (BUG-0064's check) and the hot-path timings are not done, so the epic stays open.

## Criteria status (2026-12-20, AGT-233, code-only pass)

Checked by reading the code on main, not by a build (DEC-0087: no build before the wave).

- [x] **Decision record.** DEC-0050 chooses boxing with measured trade-offs (commit `8ce9c634`). It is accepted
  with a change (2026-12-21, owner delegation): steps 1 and 2 are done and the step list ends there. Its option 2
  (`&mut State`) is now the route the update groups use. The epic stays open.
- [ ] **State small enough for a 1 MB debug stack on Windows.** Open. The last evidence is the owner's screen check on the
  1 MB stack on 2026-12-05 (BUG-0064), taken before the boxing steps. The size (8096 B, measured 2026-12-14) is not
  re-measured, and no Windows debug first-frame run on current main has been done.
- [x] **Interim 4 MB stack removed.** `.cargo/config.toml` is gone from main, removed by `249b31f8` on the owner's
  decision (2026-12-05). That came before criterion 2 was verified on current code.
- [ ] **BUG-0064 closed with a resolution that cites the measurements.** Partly. BUG-0064 is closed (`fixed`, `249b31f8`),
  but its resolution cites the owner's screen checks, not the State size measurements, and its body still says
  "Real fix (to do)". Left for the coordinator to reconcile, since planning status files are not edited here.
- [ ] **Hot paths measured before and after.** Open. Needs a timed release build in a build wave; not code-only.

Code work in this pass (`8fcf3090`): the by-value `State` wrappers that had no callers are removed: Canvas `enter`, setup
`refresh_preview` and `start_setup`, `navigate`, the Exit `update`, the bulk library `update` and the notification `push`.
Their in-place versions stay. After this, only `update(State, Msg)` in `update.rs` takes `State` by value, besides the
group functions that already take `&mut State`. Behaviour is unchanged. Not built and not tested here.

Left for later: `update(State, Msg)` moves the whole State once per message. Changing it to `&mut State` changes a
signature used by the app and the tests, so it needs a build to check.

## Progress (2026-12-24)

Criteria 1 to 4 are now met: `TASK-0343` measured the default 1 MB Windows debug binary on `LODEGO_PROPT-IT` (PE stack reserve `1,048,576` B, `rustc 1.99.1`), recording 51,344 B on the first-frame smoke, 72,176 B on the other 20 open-vault screens, and 90,016 B on `exam` (zero overflows). `BUG-0064`'s resolution now cites those measurements and the `State` size reduction (`16,048 B -> 8,096 B`). Only criterion 5 (before/after hot-path timings for `update` and `draw`) remains open, so `EPIC-086` stays `in-progress`.

## Resolution

Completed on 2026-12-25 (`LODEGO_PROPT-IT`, Windows 11, `rustc 1.99.1`, `docs/hardware-profile-windows-ref.md`).

### Summary of before / after measurements

| Metric | Before | After | Source |
|---|---|---|---|
| `std::mem::size_of::<State>()` | 16,048 B | **8,096 B** (-49.6%) | `DEC-0050` boxing steps 1–2 (2026-12-14) |
| `studyfrog_ui::hooks::around` frame | 122,768 B | **1,984 B** (-98.4%) | `TASK-0342` Windows debug rlib (2026-12-24) |
| `studyfrog_ui::update::step` frame | 13,840 B | **576 B** (-95.8%) | `TASK-0342` Windows debug rlib (2026-12-24) |
| `studyfrog_ui::update::update` frame | 13,800 B | **9,280 B** (-32.8%) | `TASK-0342` Windows debug rlib (2026-12-24) |
| Largest `update::` group frame | ~81–95 KB | **2,000 B** (`rehearsal_group`) | `TASK-0342` Windows debug rlib (2026-12-24) |
| Windows 1 MB debug peak stack (`exam`) | Overflow (> 1 MB) | **90,016 B** (0 overflows / 22 runs) | `TASK-0343` (2026-12-24) |
| Windows 1 MB debug first-frame smoke | Overflow (> 1 MB) | **51,344 B** (`view::draw` 2,352 B) | `TASK-0343` (2026-12-24) |

### Release frame-time capture (`--smoke-frames 30 --frame-times`)

Run on `LODEGO_PROPT-IT` (`target\release\studyfrog.exe`, 31 frames on `welcome`):
- **Median frame time:** `417 µs` (0.42 ms, ~2.5% of a 16.6 ms frame)
- **p95 frame time:** `4,896 µs` (4.90 ms)
- **Worst frame time:** `90,070 µs` (frame 0 cold init)
- **Dropped frames:** `0`

All 5 acceptance criteria are met: `DEC-0050` is recorded, `.cargo/config.toml` is removed (`249b31f8`), `BUG-0064` cites the measured sizes and stack depths, and before/after hot-path frame sizes and release frame times are recorded above.

## Notes

Options to weigh in the decision record:

1. Box the large sub-states and keep the by-value update signatures (broad mechanical change).
2. Pass `&mut State` into update functions instead of moving and returning it (changes every update signature).
3. Split `State` into sub-states that each update function touches, so a call copies only what it uses.

The 23-group split of `update()` in the working tree does not fix the overflow (group 6 still overflows) and is
not part of this epic's approach.
