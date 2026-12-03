# DEC-0011: How the app knows a layout is touch-capable (BUG-0063)

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** BUG-0063, STORY-0265
- **ADR:** none

# DEC-0011: How the app knows a layout is touch-capable

This is a proposal. It does not decide the rule. Nothing in the issue files, `BOARD.md` or the code changes with it.

## Context

STORY-0265 turns on the PDF viewer's 44 pt touch layout (DEC-0008) once egui delivers an `Event::Touch` to the
viewer. The code is `crates/studyfrog-ui/src/view/pdf_touch.rs`:

- `observe(ctx)` (line 125) scans `ctx.input(..).events` each frame and, on any `Event::Touch`, inserts a temporary
  flag into egui's `Context` data under `layout_key()`.
- `active(ctx)` (line 133) reads that flag. It defaults to `false`, and it is never cleared during the session.
- `min_height`, `button`, `add_wide` and `scope` in the same file read `active` and raise controls to `TOUCH_MIN`
  (44.0, line 119). `pdf_notes.rs`, `pdf/toolbar_nav.rs`, `pdf/more_menu.rs` and `pdf.rs` (line 120) call them.

The rule is marked provisional in DEC-0008 (Implementation section). BUG-0063 asks for the rule to be recorded, with
its options, and tested. Its acceptance criteria are: a decision record exists, and "a device that reports no touch
events keeps the desktop layout".

Three facts shape the options:

1. The current rule is a session flag, not a device fact. The layout is off on every launch until the first touch,
   even on a touch screen. The first touch also moves the page once, because the taller header pushes it down
   (DEC-0008, Implementation).
2. The app already has a second touch signal. `write_touch.rs` decides per press whether the press is a `touch` or a
   `mouse` (`Event::Touch` in the same frame, or a finger still down). So two rules exist for "touch", and they can
   disagree.
3. Neither egui nor winit exposes a device capability. What they expose is an event after a touch has happened.
   Details under Options.

### What the stack reports (egui 0.37.0, winit 0.30.13, egui-winit 0.37.0)

Versions are from `Cargo.lock`. Source paths are in the local cargo registry; the docs.rs links are the public pages
for the same versions. The docs.rs pages were not opened in this session; the statements come from the source.

- **`Event::Touch`** is documented as reported "on touch screens, ... *in addition to* `PointerMoved`,
  `PointerButton`, `PointerGone`". Source: `egui-0.37.0/src/data/input/event.rs` line 145.
  https://docs.rs/egui/0.37.0/egui/enum.Event.html
- **`InputState::has_touch_screen()`** returns `!self.touch_states.is_empty()` and is documented "True if we have ever
  received a touch event". It is a session signal, the same as the current rule. egui uses it for scroll areas
  (`scroll_area.rs` lines 222 to 238), window title bars and text selection.
  Source: `egui-0.37.0/src/input_state/mod.rs` lines 865 to 867.
  https://docs.rs/egui/0.37.0/egui/struct.InputState.html
- **Mouse does not produce touches here.** `egui-winit` 0.37.0 has a `simulate_touch_screen` flag (documented "mouse
  inputs will be treated as touches... Creates duplicate touches"). It defaults to `false`, and the source has no
  public setter, so a mouse click emits `PointerButton` only. Source: `egui-winit-0.37.0/src/lib.rs` lines 117 to 121,
  190, 898 and 939. (Checked with grep; that the 0.37.0 release has no setter is from the source read, not from docs.)
- **Real touch events** come from winit's `WindowEvent::Touch`, which egui-winit turns into `Event::Touch` with the
  phase, id and position (`egui-winit-0.37.0/src/lib.rs` lines 424 to 440 and 960 to 970).
- **winit on Windows** reads `GetSystemMetrics(SM_DIGITIZER)` and, only if `NID_READY` is set, calls
  `RegisterTouchWindow`. The result is not exposed to the app.
  Source: `winit-0.30.13/src/platform_impl/windows/window.rs` line 1131.
  https://docs.rs/winit/0.30.13/winit/event/struct.Touch.html (the page lists `force` platforms; it does not list a
  capability query; from DEC-0007).
- **No pointer-type API.** `egui-0.37.0` has no `PointerType` or pen type (grep of `src/`). This matches DEC-0010.
- **Platform capability APIs (not verified here):** Windows `GetSystemMetrics` with `SM_DIGITIZER` and
  `SM_MAXIMUMTOUCHES` (Microsoft Learn, from memory). Linux has no portable query in our stack; libinput or udev
  `ID_INPUT_TOUCHSCREEN` would need a new dependency or sysfs parsing. Calling Windows APIs needs `unsafe`, which
  P9 forbids workspace-wide (DEC-0007, Question 1).

## Options

### Option A: a setting the user chooses (Auto, Touch, Desktop)

The user picks the layout in settings. The default is Auto, and Auto needs a rule, so A is only useful combined with
B, C or D.

- **Cost:** a persisted field in `studyfrog-config` (serde default, so existing config files still load), a settings
  row, and a test per value. No `unsafe`, no new crate. The config crate already has round-trip tests for other
  settings (for example the pen round trip in commit e0743369).
- **Failure cases:** users with a touch screen do not know the setting exists and stay on the small controls. A
  wrong Auto rule still shows the wrong layout to people who never open settings. A forced Touch layout on a mouse
  desktop shows 44 pt controls with no benefit.
- **Evidence:** the three-value override is in line with the density setting in `theme_apply.rs` (lines 29 to 36), which
  the user already has. Not verified how the settings screen lists options.

### Option B: the platform's reported pointer or touch capability

The app asks the OS whether a touch digitizer exists, and sets the layout from that, not from events.

- **Cost:** Windows needs an FFI call (`GetSystemMetrics`), which P9 forbids without an ADR. Linux needs a new
  dependency (libinput or udev) or parsing `/sys/class/input`. Either way the check runs at startup and is tested by
  injection only, because the reference machine has no touch screen recorded.
- **Failure cases:** a digitizer that exists but is disabled, a pen-only tablet that reports a digitizer and cannot
  be used for finger input, an external touch monitor on a desktop, and a convertible laptop used with the keyboard.
  The result can be a false positive (desktop shows touch controls) or a false negative (touch screen, desktop
  layout). None of these are tested here.
- **Evidence:** no capability query in egui 0.37.0 or winit 0.30.13 (sources above). Windows and Linux APIs are
  **unverified** from memory. This option is the only one that can say "no touch device" before any touch happens.

### Option C: the first touch event (current rule)

The layout turns on for the session at the first `Event::Touch`. This is what is in the code now.

- **Cost:** none. Already built, tested in `tests/pdf_touch_targets.rs` (`touch_layout_every_viewer_control_is_at_least_44_points`
  and `desktop_layout_keeps_the_density_height`, line 157) and in the unit tests of `pdf_touch.rs`.
- **Failure cases:** (1) every launch starts in the desktop layout on a touch device until the first touch, so the
  first screen is the small one. (2) The first touch causes a one-time page move (DEC-0008). (3) A touch screen used
  only with a mouse stays desktop, which is correct for the acceptance criterion but means it never gets the touch
  controls. (4) The rule is per session, so it cannot be turned off without a restart.
- **Evidence:** the criterion "no touch events keeps the desktop layout" is met by the desktop test. The
  "touch detected on launch" case is not met. The layout does not depend on the OS, so it is the same on Windows and
  Linux.

### Option D: a combination (recommended)

Auto works as in C, and a flag is remembered in the config file. If a touch was seen in an earlier session, the touch
layout is on from the first frame. Later, the setting from A can override Auto.

- **Cost:** one `bool` in `studyfrog-config` (default `false`), read once at startup into the egui context, and
  written once, on the first touch of the session, not per frame. A failed write is logged and ignored. The
  override from A is a separate step and is not needed now.
- **Failure cases:** the flag is stale on a shared machine, so a mouse user sees the touch layout until the owner
  clears it. A config write that fails leaves C's behaviour. The first run after install still has the C behaviour.
- **Evidence:** it uses egui's own touch signal (`has_touch_screen` semantics) and needs no FFI. It keeps the
  acceptance criterion, because no touch event and no remembered flag means desktop.

## Decision

Accepted 2026-12-02 as recommended in this record; see Consequences for what it means for the work items.

**Recommendation: Option D, in two steps.**

1. Keep the first-touch rule (C) as the automatic detection, and remember it in the config file (`touch_seen`,
   default `false`). The layout starts in touch mode on later launches, so the desktop first screen on a touch device
   goes away after the first run. No FFI, no new dependency, no `unsafe`.
2. Add the A override (Auto, Touch, Desktop) in a later issue, once the owner wants to force a layout. It is not
   needed to close BUG-0063.

Reasons:

- B is the only option that detects hardware before a touch, but it needs an FFI call that P9 forbids, has no
  Linux path in the current stack, and its false positives and negatives are not tested.
- C is correct for the stated criterion but starts every launch on the desktop layout. That is the problem BUG-0063
  describes.
- A alone pushes the decision to the user and still needs a default rule.
- D fixes the launch problem with one persisted bool, using the same signal egui already uses.

The owner should also decide whether `write_touch.rs` (per-press touch or mouse) and `pdf_touch.rs` (session layout)
should share one flag. This proposal does not merge them.

## Consequences

If D is accepted, the following changes are needed. None of them is made by this proposal.

**Code**

- `crates/studyfrog-config`: add `touch_seen: bool` (serde default `false`) to the settings struct that holds app
  preferences (`app.rs` or `app_appearance.rs`; which one is to be confirmed when the change is made). Add a
  `load`/`save` pair through the existing config path.
- `crates/studyfrog-ui/src/view/pdf_touch.rs`: `observe` writes the flag once, on the first touch of a session, using
  the config path; `active` reads the in-memory flag, which is seeded from the config at startup. Keep the file under
  250 lines (it is already in the 150 to 200 range; check with `wc -l`). Put any new helper in a separate file if it
  grows.
- No change to `view/mod.rs` (at the 250-line limit, per DEC-0008) and no change to `write_touch.rs` in this step.
- No `unsafe`, no new crate.

**Tests**

- Unit (`pdf_touch.rs`): `active` is false with no events; `observe` with one `Event::Touch` makes it true; the
  seeded flag from the config makes `active` true before any event.
- Config: a missing `touch_seen` key loads as `false`; a round trip keeps `true`.
- Integration (`crates/studyfrog-ui/tests/pdf_touch_targets.rs`): keep `desktop_layout_keeps_the_density_height`; add
  a test that a mouse-only session keeps the density height; add a test that a session seeded with `touch_seen = true`
  lays out the 44 pt controls on the first frame, with no touch event.
- BUG-0063 acceptance: the first test above is the "device that reports no touch events" criterion.

**Documents (when accepted, by the coordinator)**

- `DEC-0008` Implementation: the "provisional" sentence points to DEC-0011.
- `BUG-0063`: the decision link and the test names are added, and the status moves through the board.
- `CHANGELOG.md` entry under `[Unreleased]`, naming BUG-0063.

**Open items**

- Whether a device with a touch screen but no touch events in a session should be reported at all. The proposal says
  no.
- Option B's Windows and Linux APIs are not verified. If the owner wants B later, a separate ADR is needed first.

## Sources

- egui 0.37.0 `Event::Touch` and `InputState::has_touch_screen`: local registry sources (paths above); docs.rs pages
  https://docs.rs/egui/0.37.0/egui/enum.Event.html and https://docs.rs/egui/0.37.0/egui/struct.InputState.html (not
  opened).
- egui-winit 0.37.0 `simulate_touch_screen` and touch translation: local registry source.
- winit 0.30.13 `Touch`: https://docs.rs/winit/0.30.13/winit/event/struct.Touch.html (from DEC-0007).
- winit 0.30.13 Windows `SM_DIGITIZER`: local registry source, `platform_impl/windows/window.rs` line 1131.
- DEC-0007, DEC-0008, DEC-0010 (accepted), BUG-0063.

## Unverified in this proposal

- The Microsoft `GetSystemMetrics` pages for `SM_DIGITIZER` and `SM_MAXIMUMTOUCHES` (cited from memory).
- Linux touch detection through libinput or udev `ID_INPUT_TOUCHSCREEN` (not checked).
- Whether a touchpad produces `Event::Touch` under winit on any platform (not checked; the proposal assumes it does not).
- The exact settings structure in `studyfrog-config` (file names only were read).
- The behaviour of the egui 0.37.0 docs.rs pages; the statements come from the source, not from the public pages.
