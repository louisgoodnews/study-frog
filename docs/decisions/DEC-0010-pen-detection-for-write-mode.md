# DEC-0010: Pen detection for write mode: how a pen is told apart from a finger and a mouse

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator (agent a9e4f41 under the owner's 2026-12-01 instruction)
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0266, DEC-0007, STORY-0263, EPIC-084
- **ADR:** none

# DEC-0010: Pen detection for write mode

## Context

STORY-0266 has an acceptance criterion that pen input "is recognised as pen, not as touch", tested by recording the
pointer type. DEC-0007 (accepted) settles the finger path for v1: finger and mouse write in write mode, the pointer
type is recorded on each stroke, and "pen support is a separate decision that needs an ADR for any Windows FFI".
DEC-0007 does not say how a pen is detected, and STORY-0266 cannot record a `pen` type from the events it receives
without a decision on the detection method.

What the code does today (STORY-0266, this branch): each stroke records `mouse` or `touch` from the egui events of the
press (`Event::Touch` in the same frame, or a finger still down, means `touch`). The `pen` value exists in the ink
file format and in `PointerKind`, and no input path produces it.

The facts that bound the options (from DEC-0007, not re-checked here):

- egui 0.37 and winit 0.30.13 do not report a pen as a separate pointer type. A pen may arrive as a touch or as a
  mouse, depending on the platform (**unverified** for each platform in this repository).
- A Windows pen can be told apart with `GetPointerPenInfo` (`WM_POINTER`), which is FFI. P9 forbids `unsafe` without
  a wrapper crate and an ADR.
- Wayland and libinput tablet events could identify a pen on Linux; winit does not expose them (DEC-0007, issue #99
  summary, **unverified**).
- The reference machine has no pen or touch screen recorded, so no pen path can be tested there.

## Options

### Option A: keep touch and mouse only, and reword the criterion

Accept that v1 records `mouse` or `touch`. The "recognised as pen" criterion moves to the pen decision, and STORY-0266
is closed on the finger path. No `unsafe`, no new dependency.

- Cost: none now. A pen that the platform reports as touch is recorded as `touch` until a pen path exists.
- Blocks: pen-only writing (the "pen only" option in STORY-0266 open questions) and pressure (DEC-0007 question 2).

### Option B: Windows pointer FFI behind an ADR

Read `GetPointerPenInfo` for each pointer event on Windows, with a wrapper crate if one exists that P9 accepts, and
record `pen` for `PT_PEN` pointers.

- Cost: a Windows-only path, an ADR under P9, and a pen device for testing (the owner's hardware; none on the
  reference machine).
- Blocks: nothing else; Linux stays on `mouse` and `touch`.

### Option C: a Linux pen path through libinput or Wayland, when winit exposes it

Wait for winit to expose pen pointers (or add a wrapper), then map them to `pen`.

- Cost: depends on winit; no date is known. The Linux path would need its own ADR if it needs FFI.
- Blocks: the Linux pen case until winit changes.

## Decision

Option A for v1. Chosen rule:

- Each stroke records the pointer kind of its press: `touch` when the press comes with a touch event or a finger is
  down, `mouse` otherwise. The file format and `PointerKind` reserve `pen`; no input path produces it.
- A stroke recorded as `pen` keeps that kind when it is written and read again (tested in
  `tests/pdf_ink_pointer.rs`), so a later pen path needs no change to existing files.

Rejected:

- **B (Windows `GetPointerPenInfo` FFI now).** It needs `unsafe` or a wrapper crate and an ADR under P9, and no pen
  device exists on the reference machine or in the repository to test it. Building it now would add a platform path
  nobody can verify. It is reopened when the owner names a pen device and accepts an ADR.
- **C (wait for winit or a Linux tablet path).** No date for winit pen support is known (DEC-0007, unverified), so v1
  would wait indefinitely. It is reopened when winit exposes pen pointers.

Reason: DEC-0007 settles the finger path for v1 and says pen support is a separate decision; DEC-0008 settles the
44 pt touch size for the controls that a pen or a finger uses. Nothing in those records requires a pen path in v1.

## Consequences

- STORY-0266 criterion 5 is reworded to match this decision: "pointer type is recorded per stroke (mouse or touch), a
  stroke recorded as pen keeps its kind through the ink file, and pen detection is out of v1 (DEC-0010)". The original
  wording ("recognised as pen, not as touch") cannot be met on this platform without option B or C, so it is not
  claimed as verified.
- No code changes beyond STORY-0266.
- The owner may overrule this record; it was decided under the coordinator's delegation, not by the owner.
