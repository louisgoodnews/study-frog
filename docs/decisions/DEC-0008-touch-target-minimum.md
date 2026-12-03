# DEC-0008: Minimum touch-target size for the app and the PDF viewer

- **Status:** accepted
- **Date:** 2026-12-01
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0265, EPIC-084
- **ADR:** none

# DEC-0008: Minimum touch-target size for the app and the PDF viewer

## Context

STORY-0265 (pinch zoom and one-finger pan on the PDF viewer) has acceptance criterion 6: "Touch targets for the new
controls meet the minimum size in `docs/design/ui-strategy.md`". The story adds no controls (the gestures are not
controls), so the criterion cannot be measured as written. The owner needs to set (a) the minimum size the app uses
for touch and (b) whether that rule applies to the PDF viewer's existing controls.

The repository holds three different numbers for the same idea:

- `docs/design/ui-strategy.md` section 6 (line 68): "Minimum target 44 px on touch-capable layouts (AAA, criterion
  2.5.5), and at least 24 px everywhere (AA, criterion 2.5.8)." Section 8 row 4 lists "44 px touch targets and touch
  layout" under EPIC-084.
- `docs/specs/ui-colour-and-type.md` (line 150) and `crates/studyfrog-ui/src/theme.rs` line 136: `MIN_TARGET = 36.0`
  points, applied to `kit::primary_button` (`view/kit.rs` line 39), the Zen-mode run buttons and some list and home
  buttons. The doc calls it "the least height of a primary action" (Fitts's law), not a touch minimum.
- `crates/studyfrog-ui/src/theme_apply.rs` lines 29-36: the default control height (`interact_size.y`) by density is
  26 pt (Compact), 30 pt (Comfortable, the default) and 34 pt (Spacious).

Other points found while checking:

- The story's wording "the 36 pt target the app already uses for its buttons" is only partly true. 36 pt applies to
  primary actions. Ordinary buttons use the density height, 26 to 34 pt. Several explicit sizes are smaller still
  (for example 24 pt and 28 pt in `view/profiles.rs`, `view/modal_transfer_import.rs`, `view/preview.rs`).
- `docs/research/ui-guidelines.md` line 9 gives 24 px (WCAG 2.2 SC 2.5.8) as the target, and says the GNOME HIG
  reference is "from memory and unverified".
- The PDF viewer's controls are in `crates/studyfrog-ui/src/view/pdf.rs` (header Previous, Next, More and the search
  field), `view/pdf/toolbar_nav.rs` (page field and the Fit menu items), `view/pdf/more_menu.rs` (zoom in and out,
  search hits, side panels) and `view/pdf/ink.rs` (Write, Erase and Undo). They use the default button size, so they
  inherit the density height of 26 to 34 pt. The page field is a drag value, not a button.
- Pinch and drag (`view/pdf_touch.rs`) are gestures with no visible target, so they are outside any size rule.

Scope of this decision: the minimum size of a touch target in points, the standard it cites, and whether the rule
covers the PDF viewer's existing controls. It does not change any code, issue or board item.

## Options

### Option A: keep the existing 36 pt target (`MIN_TARGET`)

Keep `MIN_TARGET = 36` and apply it to all touch-relevant controls.

- Matches what the code already does for primary actions, so the change is small.
- Below the platform guidance cited in Option B. 36 pt is smaller than the 44 pt of WCAG 2.5.5 (AAA) and Apple (see
  below). It is larger than the 24 CSS px of WCAG 2.5.8 (AA).
- Conflicts with `docs/design/ui-strategy.md`, which says 44 px. Either that document or the code would need to change.
- Does not solve the fact that ordinary buttons are 26 to 34 pt.

### Option B: the platform guideline sizes

Use a size from the published guidance on touch. Four sources were checked:

1. **WCAG 2.5.5 Target Size (Enhanced), level AAA:** "The size of the target for pointer inputs is at least 44 by 44
   CSS pixels", with exceptions for equivalent targets, inline text links, user-agent-set sizes and essential
   presentation. Verified: https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html
2. **WCAG 2.5.8 Target Size (Minimum), level AA:** "at least 24 by 24 CSS pixels", with exceptions. Verified:
   https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
3. **Apple Human Interface Guidelines, Buttons:** a hit region of at least 44 x 44 pt, and 60 x 60 pt on visionOS. The
   figure was taken from a search result snippet on the Apple developer site, not from the fetched page. The fetch
   returned only the page title, so the wording and visionOS figure are **partly unverified**. Source:
   https://developer.apple.com/design/human-interface-guidelines/buttons . The Games page table, which lists 44 pt
   default and 28 pt minimum for iOS and iPadOS, is **unverified** (seen only in a search snippet):
   https://developer.apple.com/design/human-interface-guidelines/designing-for-games
4. **Android accessibility, touch target size:** "Consider making sure these elements have a width and height of at
   least 48dp", about 9 mm physically; a recommended 7 to 10 mm for touchscreen objects. Verified:
   https://support.google.com/accessibility/android/answer/7101858

Sub-option B1: 44 pt minimum on touch-capable layouts. This follows `docs/design/ui-strategy.md` and WCAG 2.5.5 (AAA),
and it is close to Apple's 44 pt. It is below Android's 48dp.

Sub-option B2: 48 pt minimum, following Android. This is the largest, and it would enlarge every control on the
desktop-first layout.

Note: WCAG counts CSS pixels and egui counts points, which scale with the interface zoom. Treating 1 pt as 1 CSS px
is an assumption of this proposal and is **unverified** for this app.

### Option C: a size chosen only for the PDF viewer

Set a size (for example 44 pt) for the PDF viewer's controls only, and leave the rest of the app at its current sizes.

- Limits the change to the screen that gets touch input in EPIC-084.
- Creates two rules for one app. A learner who moves from the PDF viewer to the rest of the app would meet a
  different touch rule, and the density setting would need a second exception.
- The gesture stories (STORY-0265, STORY-0266) are about the viewer, so the scope fits. The rest of the app's
  controls are not touched by this epic.

## Decision

**Accepted 2026-12-01 as recommended in this record; see Consequences for what it means for the work items.

Recommendation (for the owner to accept or reject): adopt Option B1 for touch-capable layouts, a 44 pt minimum
hit height, which matches `docs/design/ui-strategy.md`, WCAG 2.5.5 (AAA) and Apple's 44 pt. Apply it as follows:

1. The rule applies to every control a touch user can reach: the new controls in EPIC-084 and the PDF viewer's
   existing controls (header Previous, Next and More; the Fit menu; zoom in and out; the search-hit and side-panel
   items; Write, Erase and Undo). It does not apply to the page field, the mouse wheel or the pinch and drag gestures,
   which have no visible target.
2. The rule is not applied to desktop-only layouts. Touch-capable layouts are the trigger, so the density defaults stay
   as they are for mouse users.
3. The existing `MIN_TARGET` (36 pt) stays for primary actions, as a desktop minimum, and does not become the touch
   standard.
4. WCAG 2.5.8 (24 CSS px, AA) is the floor for every control on every layout. The current densities already meet it
   (26 pt minimum default height).

Why B1 over the others: A is below the AAA and Apple figures the project already cites. B2 goes beyond the platform
figure the project has chosen, and would enlarge every control on the desktop layout. C creates a second touch rule
inside one app. B1 is the value the project's own design document already states, so it is the smallest change in
the number of rules.

STORY-0265 can be closed against this decision without new controls: the gesture stories add no visible controls, and
criterion 6 becomes "not applicable" once the owner accepts the rule for the existing viewer controls (see
Consequences).

## Consequences

If B1 is accepted:

- **Existing PDF viewer controls that would change on a touch layout** (current default height 26 to 34 pt, so each
  would need to grow to 44 pt): the header Previous, Next and More buttons (`view/pdf.rs`), the Fit menu items
  (`view/pdf/toolbar_nav.rs`), the zoom in and out items and the search-hit and side-panel items in `more_menu.rs`,
  and Write, Erase and Undo in `view/pdf/ink.rs`. The page field (a drag value) needs a separate check.
- **Explicitly sized controls below 44 pt** would need the same change if they are reachable on touch. Examples found:
  24 pt and 28 pt buttons in `view/profiles.rs` and `view/modal_transfer_import.rs`, and 28 pt in `view/preview.rs`.
  The list is not exhaustive; a search for `min_size(` with heights under 44 is needed before implementation.
- **`MIN_TARGET` (36 pt)** stays as the desktop primary-action minimum. Changing it would widen every primary button.
- **`docs/design/ui-strategy.md`** already says 44 px. Its wording would need "pt" to match the code's unit, and the
  "touch-capable layout" trigger needs a definition (not yet in the code; `theme_space` has no touch flag).
- **Tests:** `tests/zen_mode.rs` asserts the 36 pt height of primary buttons. A touch layout test would be new.
- **STORY-0265 criterion 6** is then answered by this decision, with no new controls to measure. The story stays
  `in_progress` until the owner accepts or rejects this proposal.
- **Not decided here:** whether a touch-capable layout is detected by the OS, by a setting, or by the first touch
  event. That is a separate question for the owner.

## Implementation

Made for STORY-0265 on branch `feat/story-0265-touch-targets` (2026-12-01).

- **Touch layout:** `crates/studyfrog-ui/src/view/pdf_touch.rs` (beside the gestures; `view/mod.rs` is at the 250-line
  limit). The layout is on for the session once egui delivers a
  touch event to the PDF viewer, and stays on, so the controls do not change size between frames. This detection is
  the "first touch event" option; the question of OS or setting detection is still open with the owner. The first
  touch moves the page once, because the taller header pushes it down; the pinch and pan tests in
  `tests/pdf_touch.rs` start after that first touch, so the page does not move during a gesture.
- **Changed, touch layout only:** the viewer's header, notes and ink rows and its More menu and Panels submenu are
  raised to 44 pt high (the menus need their own scope, because popups start from the app style). Previous and Next get
  a 44 pt minimum width, the page number field is 44 pt wide, and the notes colour swatches are 44 pt (they were 22 pt).
- **Desktop layout:** unchanged. The density height stays (30 pt at the default density), and the test checks that
  Previous stays below 44 pt.
- **Measured** in `crates/studyfrog-ui/tests/pdf_touch_targets.rs` in the touch layout, with More and Panels open: Previous,
  Next, More, Back to library, Zoom in, Zoom out, Fit width, Fit page, Previous hit, Next hit, Copy selection, Arrange
  pages, Panels, Outline, Pages, Notes, Extract, Hide, Highlight selection, Place note, Write, Erase, Undo, Clear page,
  the colour swatches, the search field and the page number. Every one is at least 44 x 44 pt.
- **Not changed, found while measuring:**
  - The desktop colour swatches stay at 22 pt, below the 24 pt floor that this record sets for every layout. The task
    allowed the desktop size to stay, so the owner should decide whether to raise them.
  - The app's own chrome outside the viewer (window buttons 32 pt, the sidebar and navigation 26 pt, "+ Create" 20 pt)
    is not part of STORY-0265 and stays below 44 pt in the touch layout.
  - The page number field is included, although item 1 above left it out. It needs the width as well as the height.

## Sources

- WCAG 2.2, 2.5.5 Target Size (Enhanced): https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html (verified)
- WCAG 2.2, 2.5.8 Target Size (Minimum): https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html (verified)
- Apple HIG, Buttons: https://developer.apple.com/design/human-interface-guidelines/buttons (44 x 44 pt, from a search snippet; **partly unverified**, the fetched page had no body text)
- Apple HIG, Designing for games (size table): https://developer.apple.com/design/human-interface-guidelines/designing-for-games (**unverified**, seen only in a search snippet)
- Android accessibility, touch target size: https://support.google.com/accessibility/android/answer/7101858 (verified: 48dp)
- Repository: `docs/design/ui-strategy.md` section 6; `docs/specs/ui-colour-and-type.md` line 150;
  `crates/studyfrog-ui/src/theme.rs` line 136; `crates/studyfrog-ui/src/theme_apply.rs` lines 29-36;
  `crates/studyfrog-ui/src/view/kit.rs` line 39; `docs/research/ui-guidelines.md`.

## Unverified in this proposal

- `docs/decisions/README.md` and the DEC file format: **not found**. `docs/decisions/` did not exist before this
  change. This file follows the front matter of the issue files and the layout of `docs/adr/`. It needs checking
  against the owner's format.
- The exact Apple wording and the visionOS figure (60 pt) come from a search snippet, not from a fetched page.
- Treating egui points as CSS pixels for the WCAG figures.
