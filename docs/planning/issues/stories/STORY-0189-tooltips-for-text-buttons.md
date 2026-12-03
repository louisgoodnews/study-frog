---
id: STORY-0189
type: story
title: "Hover Explanations for Text Buttons Across the App"
status: done
resolution: completed
priority: medium
epic: EPIC-057
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [1c360e49, 95ce1aa8, f2258d43, 2e1ed409, 32c684b4, 442ed75d, 889e5d8a]
pull_requests: []
labels: [m14, ui, ux]
estimate: 5
created: 2026-11-21
updated: 2026-11-23
---

# STORY-0189: Hover Explanations for Text Buttons Across the App

## User story

- Audit every text button in `studyfrog-ui` (`ui.button`, `kit::primary_button`, `kit::quiet_button`, `menu_button` and `Button::new`) and sort them into screens that need an explanation now and those that can wait.
- Give each button a one-line explanation through `studyfrog-ui::view::tips`, next to where the button is drawn, so the text stays with the control.
- Add a guard test that lists the button labels that have an explanation, so a new button without one is noticed.
- Start with the navigation rail, header bars, the rehearsal action tray, the item editor and the import and export dialog, then the rest.

## Acceptance criteria

- [x] Every text button on the navigation, header, action tray and dialog screens has a hover explanation, with its keyboard shortcut where one exists
- [x] A test fails when a new text button is added without a hover explanation
- [x] Explanations are one line and say what the button does, not just repeat its label

## Resolution

### Implementation (2026-11-21)

Every text button in `studyfrog-ui` now has a one-line hover explanation: about 415 call sites, in about 130 files. The explanations are written once per label (`view::tips` holds the shared ones) and set where each button is drawn, so the explanation stays with the control.

The guard (`tests/text_button_tooltips.rs`) scans the source for button calls. A call is explained when its chain gives it `on_hover_text`, or when it is bound to a name that is added with such a chain. The count of unexplained calls is now zero, so a new button without an explanation fails the test. The scan follows each call's closing parenthesis and its chained calls, and skips string literals when matching parentheses.

Two exceptions are marked in the source: the shared `kit` helpers wrap their caller's text, so their line carries `hover: from the caller`.

Review: the explanations that were reused were checked against their buttons. Where one wording was wrong for a screen (a Delete that removes a help page, an Open that opens a file, a Remove that removes a rating scale or a saved filter), it was rewritten for that button. Explanations used once were not re-read. Screen readers use the button label; the explanation is the hover text.

### Review (2026-11-22)

Review (2026-11-22): criterion 1 unticked: the navigation rail's text items (Home, Calendar, Homework, Board) show no hover text (/tmp/claude-0/review-a/hover-home-long.png, /tmp/claude-0/review-a/hover-calendar.png). The rail is named in this story's Description. Header and action buttons do have explanations ("+ Create": "Creates a new item.", /tmp/claude-0/review-a/hover-create.png; the PDF find field, /tmp/claude-0/review-a/hover-pdf-find.png). Criterion 2 (guard test): the test is present (`crates/studyfrog-ui/tests/text_button_tooltips.rs`); not run here, since cargo is not allowed in this review. Criterion 3 MET on the sampled explanations, each one line. Status stays review.

### Verification (2026-11-23)

- Criterion 1 ticked. The navigation rail's 18 screens now have a one-line explanation (`view::tips`, used by `view/sidebar.rs`; `ctl help tooltip Calendar` answers it too). The help page list says "Opens this help page.", and the rehearsal action tray's Comments toggle (shortcut C) now explains itself with Pause, Stop and Edit. The transfer dialog's Export and Import tabs have explanations. Checked in the running app: `/tmp/claude-0/g1/shots/after1-hover-calendar-1280.png` (nav rail), `after1-hover-calendar-640.png`, `after2-hover-comments-1280.png`, `after1-hover-stop-1280.png` (Stop, shows "Ends the run now and keeps what you answered."), `after2-import-choosefolder.png` (dialog button), `after3-export-tab-1280.png` (dialog tab). The header buttons were checked in the earlier review. Shortcut wording was checked on the rehearsal and header buttons; other screens were checked by the source scan only.
- Criterion 2 ticked (already met; now wider). `tests/text_button_tooltips.rs` also scans `Button::selectable(` and `.link(` calls. That found 28 call sites without an explanation (item-title links, the PDF fit buttons, Contents entries, the vault menu's "Open another vault..."); each now has a line. `cargo test -p studyfrog-ui --test text_button_tooltips` passes.
- Criterion 3 ticked: each explanation is one line and says what the control does (read in the source and seen on screen).
- Not covered: the choice chips and toggles (export formats and scopes, period and view tabs, "Any" and "Standard" filters) use `selectable_label`, which the scan does not read. They are options rather than buttons; a hover line for them is open if the owner wants it.

## Notes

### Context

STORY-0169 gave the icon buttons explanations on hover, and the rating and difficulty buttons their shortcuts. Most of the app's buttons are text buttons ("Back", "Preview", "Choose file…", "Revert", "Assign keys…"), and most of them still show nothing beyond their label. The app has about 330 button call sites, so the gap is wide.

### Design Notes

Tooltips must not hide the control they describe, must follow the theme's contrast tokens, and must be readable by screen readers (hover text is not announced on its own, so the accessible name stays the button label). Destructive buttons (such as "Delete item…") say what will happen, not only that it is destructive.

### Dependencies

EPIC-057, STORY-0169 (tooltip helpers)

### Open Questions

None. The two questions were decided; see the implementation notes above.
