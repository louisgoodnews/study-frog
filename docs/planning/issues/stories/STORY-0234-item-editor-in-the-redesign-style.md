---
id: STORY-0234
type: story
title: "Item editor (Editor screen) in the redesign style"
status: done
resolution: completed
priority: medium
epic: EPIC-073
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [8aa97e15, 460a58bf, 531585f3, 5435e811]
pull_requests: []
labels: [m14, ui]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0234: Item editor (Editor screen) in the redesign style

## User story

The item editor: title, prompt and reference fields, the Markdown toolbar and the details pane, in the redesign style. The choice option list (STORY-0224) keeps its behaviour.

## Acceptance criteria

- [x] Redesign components on the screen
- [x] Behaviour and control-protocol answers unchanged
- [x] Tooltips on every text button
- [x] Screenshot check in both themes at 1280 by 800 (captured 2026-11-29 with an isolated STUDYFROG_HOME at 1600 by 1000 pixels, which is 1280 by 800 points at 125 percent scale; light and dark viewed, no clipping)

## Resolution

### Verification (2026-11-29)

- Redesign components: the title is the gradient panel (`view/gradient_panel.rs`), each prompt or reference field is a `home_hero::card`, colours come from `palette_of` and `style_of`. Checked in `view/editor.rs`.
- Behaviour: `tests/editor.rs`, `editor_more.rs`, `editor_views.rs`, `editor_views_more.rs`, `editor_details_notebook.rs`, `editor_details_vault.rs`, `editor_measure_ui.rs`, `item_view_layout.rs`, `note_editor.rs`, `choice_edit_form.rs`, `control_choice.rs`, `item_keys_ui.rs`, `item_color_ui.rs`, `learn_editor.rs` pass.
- Tooltips: `tests/text_button_tooltips.rs` passes.
- Resize grip: the literal `monospace(10.0)` label is now `typo::painter_font` (Caption tier), so the screen has no literal font size.
- Screenshot: not verified. `--screenshot` opens no vault and the item page needs one. Opening a scratch vault in the running GUI writes into the owner's real app data (`~/.local/share/studyfrog`), and the sandbox cannot redirect the XDG paths. The owner, or a run with an isolated app home, has to capture `item:<ULID>` at 1280x800 in light and dark. Until then the story stays in `review`.

## Notes

### Context

EPIC-073 restyles every screen of the application. Screens already done: Home, stack page, library, rehearsal, reports, settings, help, calendar, board, diary, achievements, graph, assistant and classroom. This story covers a screen that is still in the old look.

### Design Notes

Presentation only. Colours come from palette_of or style_of; no literal font sizes.

### Dependencies

- STORY-0226 (palette tokens, done).
