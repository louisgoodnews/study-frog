# DEC-0007: Touch, pen and finger input for the PDF editor (four open questions of EPIC-084)

- **Status:** accepted
- **Date:** 2026-12-01
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** EPIC-084, STORY-0263, STORY-0266
- **ADR:** ADR 0009

# DEC-0007: Touch, pen and finger input for the PDF editor

This is a proposal. It records four questions the owner must answer before STORY-0266 and the recogniser
work can start. It does not decide them. Nothing in the issue files or `BOARD.md` changes with it.

## Context

EPIC-084 asks for pen and touch writing on PDF pages, pinch zoom and one-finger pan, and a writing mode that
does not scroll the page. Four questions are still open (EPIC-084 "Open Questions"; STORY-0263; STORY-0266):

1. Which touch hardware must work first.
2. Whether pen pressure is used.
3. Which local handwriting recognition approach is acceptable, or whether conversion ships later.
4. Whether a finger writes or selects in write mode.

The research note `docs/research/pdf-ink-and-recognition.md` (STORY-0263, status `review`) records the stroke
format and the recogniser options. It measured nothing: no CPU time per page and no German or English accuracy
figure exists. Its section 6 lists these as blocking unknowns.

Facts from the repository that bound the options:

- `unsafe` is forbidden workspace-wide (P9, `docs/rules/studyfrog.md`). Any OS pen API reached from Rust
  without a wrapper crate is a P9 question that needs an ADR.
- Build versus buy is P10. Writing a handwriting recogniser is a hard general problem: buy it, measured.
- The UI toolkit is egui 0.37.0 with eframe 0.37.0; winit is 0.30.13 (`Cargo.lock`).
- Touch targets are 44 px on touch-capable layouts (`docs/design/ui-strategy.md`, section 6).
- The reference machine is an Intel Core i5-10210U, 8 logical CPUs, Linux (`docs/benchmarks/reference-1.0.0/machine.txt`,
  cited in the research note). It has no pen or touch screen recorded there, so pen behaviour cannot be
  tested on it.
- ADR 0009 (`docs/adr/0009-ai-agent-for-the-vault.md`) governs cloud calls; EPIC-084 applies it to recognition.

Repository note: `docs/decisions/` did not exist on `main` when this was written, and no DEC file exists in any
local or remote ref. The format used here follows the front-matter of the issue files and the layout of
`docs/adr/`. If a `docs/decisions/README.md` format exists elsewhere, this file should be checked against it.

## Platform facts used below

- egui `MultiTouchInfo` (egui 0.37.0) carries `zoom_delta`, `translation_delta`, `center_pos`, `num_touches`
  (at least 2) and `force`; its docs say the translation units "may depend on hardware and system settings".
  https://docs.rs/egui/0.37.0/egui/struct.MultiTouchInfo.html
- winit 0.30.13 `Touch.force` is `Option<Force>` and is documented as available on Windows 8 and later and on the Web. The page does not list Linux. https://docs.rs/winit/0.30.13/winit/event/struct.Touch.html
- Windows pen pressure is read with `GetPointerPenInfo` for a pointer of type `PT_PEN` (Windows 8 and later,
  desktop apps). https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getpointerpeninfo
  The pressure range was not read on that page (**unverified**).
- Windows legacy pen messages: a mouse message can be checked with `GetMessageExtraInfo` to tell pen from
  mouse; the page says pen events suit "real-time ink application, pen actions, and handwriting".
  https://learn.microsoft.com/en-us/windows/win32/tablet/system-events-and-mouse-messages
- winit pen support: a summary of winit issue #99 says pen pressure, tilt and azimuth are not supported in
  winit, and that mouse, touch and pen are not unified. The issue page itself was not opened (**unverified**
  beyond the summary). https://github.com/rust-windowing/winit/issues/99
- Linux tablet input: the libinput tablet documentation and the Wayland tablet protocol describe pressure as a
  tool axis. Their current contents were not read (**unverified**; search summary only).
  https://wayland.freedesktop.org/libinput/doc/latest/tablet-support.html

## Question 1: Which touch hardware must work first

| Option | Cost | What it blocks | Source for the claim |
|---|---|---|---|
| (a) Finger and mouse only. Pen events arrive as ordinary pointers, with the pointer type recorded (STORY-0266 records it) | Low. egui and winit deliver touch and mouse; no OS pen API is called, so no `unsafe` | Pen-specific behaviour (pressure, palm rejection) stays out of v1 | egui and winit docs above |
| (b) Pen through OS pointer events: Windows `WM_POINTER` / `GetPointerPenInfo`, and Wayland or libinput on Linux | High. A Windows-only FFI layer, which P9 forbids without an ADR; a Linux path that winit does not expose (issue #99 summary, **unverified**). Pen hardware is not on the reference machine, so it can be tested only on a device the owner supplies | STORY-0264 point format if pressure is wanted; STORY-0266 pen detection | Microsoft GetPointerPenInfo page; winit issue #99 summary |
| (c) Finger and pen, both at once | Highest of the three: (b) plus the finger path | Same as (b), plus both gesture sets at once | Combination of the above |

**Recommendation: (a) now, with the pointer type recorded on each stroke input.** Reasons: the finger path is the
only one that can be tested on the reference machine; the owner's pen hardware is unknown; and STORY-0266 already
records pointer type, so a pen layer can be added later without a rewrite. Pen support is a separate decision
that needs an ADR for any Windows FFI.

## Question 2: Pen pressure

| Option | Cost | What it blocks | Source |
|---|---|---|---|
| (a) Ignore pressure | None | Nothing now; pressure data cannot be recovered later | n/a |
| (b) Store one value per point, not drawn | Larger file. The point gains a third value; a schema version is avoided only if the field is optional | STORY-0264 point format, if written now | Research note section 3.2 (schema) |
| (c) Use pressure for stroke width | Needs a pen device to test, and a pen path (Question 1, option b or c) | STORY-0264 drawing and the stroke test set | Microsoft GetPointerPenInfo page |

Pressure needs a pen path to produce it. With Question 1 at (a), no device supplies pressure, so (b) would store
values that nothing writes. The research note recommended (b); this proposal differs because the answer depends on
Question 1.

**Recommendation: (a) for v1, with no pressure field reserved in the point schema (revised 2026-12-21, DEC-0128)** so that a later choice
of (b) or (c) needs no change to existing files. Revisit when the owner names a pen device.

## Question 3: Local handwriting recognition

| Option | Cost | What it blocks | Source |
|---|---|---|---|
| (a) TrOCR `microsoft/trocr-base-handwritten` through candle (already a workspace dependency) | Model download; CPU time unmeasured; line segmentation needed; English-only training per the card, no German figure | STORY-0267 and STORY-0268 until measured | https://huggingface.co/microsoft/trocr-base-handwritten (MIT, IAM, no accuracy figure; from research note, not re-opened here) |
| (b) Windows Ink recognition through the OS | Windows only; installed language packs; offline behaviour not stated; FFI for a Windows API | STORY-0267 on Linux; needs an ADR under P9 | https://learn.microsoft.com/en-gb/windows/uwp/ui-input/convert-ink-to-text (from research note) |
| (c) ocrs | Latin printed text is the stated target; handwriting unproven | STORY-0267 until tested | https://github.com/robertknight/ocrs (from research note) |
| (d) Tesseract | C/C++ FFI, which P9 forbids without an ADR; handwriting and German not stated on its page | STORY-0267 | https://github.com/tesseract-ocr/tesseract (from research note) |
| (e) Ship v1 with conversion off; manual text entry in the review dialog | Lowest. Loses the handwriting-to-note goal for v1 | STORY-0267 is reduced to manual entry; STORY-0268 is not needed for v1 | Epic acceptance criterion 2 (EPIC-084) |

Cloud recognisers (Azure AI Vision Read, Google Cloud Vision) and ML Kit and MyScript are not options for the
local question. Their sources are in the research note, section 4.2; they are out of scope here.

**Recommendation: (e) for the v1 decision, and measure (a) in parallel.** Reasons: no accuracy figure for any local
recogniser exists, and the German accuracy of the only candidate with a model card is unknown. Shipping with
conversion off is the only option that needs no measurement to be honest. Start the measurement of (a) on a German
and English sample set that the owner supplies (research note section 4.3). Choose (a) only if it meets the CPU budget
(placeholder: 3 s per page on the reference machine, research note section 6) and the owner accepts the measured
accuracy; choose (b) or (d) only with an ADR. The budget is itself unmeasured and needs owner confirmation.

## Question 4: Does a finger write or select in write mode

| Option | Cost | What it blocks | Source |
|---|---|---|---|
| (a) In write mode, finger and pen both write | None beyond STORY-0266. Palm touches become strokes until palm rejection exists (STORY-0266 notes the gap) | STORY-0266 touch rule | STORY-0266 Design Notes |
| (b) Finger always pans or selects; only the pen writes | Needs pen detection (Question 1, option b or c). With no pen path, finger-only users cannot write at all | STORY-0266 and any finger-only device | Microsoft pen-vs-mouse page (pen detection needs `GetMessageExtraInfo` or pointer type) |
| (c) A toolbar switch chooses between finger-writes and finger-pans | Small. Adds one control at touch size (44 px) | STORY-0266 controls | `docs/design/ui-strategy.md` section 6 |

**Recommendation: (a) for the finger-first v1, with write mode itself as the guard.** Write mode is already an
explicit toggle (STORY-0264), so ink cannot appear outside it. Option (b) would leave finger-only devices unable to
write, and no pen path exists yet to make it work. Revisit (b) or (c) when Question 1 chooses a pen. This differs
from the research note, section 7 item 4, which recommends (b); the difference is the dependency on Question 1.

## Decision

Accepted 2026-12-01 as recommended in this record; see Consequences for what it means for the work items.

Proposed for acceptance, one line each:

1. Touch hardware: (a) finger and mouse first; record the pointer type; pen support is a later decision that needs an ADR for any Windows FFI.
2. Pen pressure: (a) ignore for v1; no pressure field is reserved in the point schema (DEC-0128).
3. Recognition: (e) ship v1 with manual text entry; measure TrOCR through candle (a) on owner-supplied German and English samples; no OS or FFI recogniser without an ADR.
4. Finger in write mode: (a) finger writes; write mode is the guard; revisit when a pen path exists.

## Consequences

If accepted as recommended:

- STORY-0266 can start on the finger path: touch drag strokes in write mode, with pointer type recorded. Its
  open question on finger input is closed.
- STORY-0264 keeps the point format in the research note, with no pressure field reserved (DEC-0128). No change
  to STORY-0264's schema now.
- STORY-0267 is reduced for v1 to manual text entry, unless the TrOCR measurement meets the budget. The measurement
  must be recorded under `docs/benchmarks/` with the model's SHA-256 and licence (as STORY-0262 did).
- STORY-0268 (cloud recognition) stays blocked until a recogniser is chosen; if v1 ships with conversion off, it
  is deferred and the question about localhost as cloud stays open.
- Pen support, Windows Ink and Tesseract each need a separate ADR before any code. This proposal creates none.
- The stroke sidecar, the touch gesture handling in STORY-0265 and the research gate are unaffected.
- The two open items that are not part of this decision (drag selects words; whether converted notes keep the
  handwriting image) remain with STORY-0265 and STORY-0267.

Unverified in this proposal: the Windows pressure range; the content of the winit pen issue and of the libinput
tablet page; the German and English accuracy and CPU time of every recogniser; the vendor claims for Azure,
Google Cloud Vision, ML Kit and MyScript, which are taken from the research note and were not re-opened here.
