# DEC-0086: Mirrored layout for the right-to-left languages, by flags and child layouts

- **Status:** accepted (2026-12-20: the owner asked to mirror the layout for the four right-to-left languages)
- **Date:** 2026-12-20
- **Decided by:** the owner (chat, "Mirror the layout for the four right-to-left languages"); the approach is the agent's
- **Items affected:** STORY-0295 (Arabic), STORY-0296 (Hebrew), STORY-0297 (Persian), STORY-0300 (Urdu), DEC-0085
- **ADR:** none

## Question

With the text now in visual order (DEC-0085), the rest of the screen still reads left to right: the sidebar is on the
left, rows run from the left, and end-aligned actions sit on the right. How is the layout mirrored without rewriting
every screen?

## What egui allows

- `Ui::horizontal` takes its direction from the parent layout (`prefer_right_to_left`), so a row inside a right-to-left
  or right-aligned (`top_down(Align::Max)`) parent runs from the right.
- Panels build their contents with `Layout::top_down(Align::Min)`, so their rows run left to right. A child `Ui` with a
  mirrored layout is the only way to change that from outside.
- There is no `Ui::set_layout`, and there is no global direction setting.

## Decision

1. **A flag per frame.** `view::draw` stores whether the language is right to left (`mirror::remember`), read from the
   catalogue (`Catalogue::is_rtl`, via `model::ui_language::rtl`).
2. **Panels and pages.** Each panel or page closure starts with a child `Ui` laid out `top_down(Align::Max)` when the
   language is right to left (`mirror::child`). Rows inside then run from the right and their contents align to it.
   The start-side panels are shown on the right (`mirror::start_panel`), and the studio reference panel on the left
   (`mirror::end_panel`).
3. **Explicit rows.** The 51 `Layout::right_to_left` rows (end-aligned actions such as dialog buttons) read the flag and
   go left to right when mirrored (`mirror::end`). `mirror::start` is the same for the navbar's start-aligned group.
4. **Left as they are.** The content editors, the code and math views, the PDF page and the Markdown editor keep their
   direction: they hold left-to-right text.

## Verification

`crates/studyfrog-ui/tests/mirror_layout.rs`: with a vault open, the sidebar entry is left of the centre in English and
right of it in Arabic, and the help button (its label read from the Arabic catalogue) is on the other side. Every
English layout is unchanged, because the flag is off and the helpers return the layouts they replaced. The shell
tests (settings, chrome, zen mode, create dialog, script fonts) pass.

The live window did not repaint during this work (a ctl request changed the state, but no frame ran), so the
screenshots that were tried show the English start screen. The checks are geometric, from the test harness, and not
pixel comparisons.

## Limits

- **The navbar sections are positioned by computed widths.** Their order is not yet mirrored; only the start and end
  groups are.
- **Sidebar labels are not in the catalogue yet.** The sidebar's entries are English strings, so in Arabic they stay
  English (and left-to-right inside the mirrored row).
- **The PDF page, the editors and the code and math views keep their direction** by design.
- **Typed text** is still drawn left to right (DEC-0085).
- **The window's live repaint.** A ctl request does not repaint an idle window; this was seen during the check and is
  not caused by this change. It is the subject of the earlier live-window investigation.

## Consequences

- Arabic, Hebrew, Persian and Urdu have the shell and the dialog rows mirrored, and their text reads right to left.
- Visual review in the running app is still needed for the remaining screens before these languages are called done.
