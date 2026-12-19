---
id: STORY-0332
type: story
title: "Switch the interface language through the ctl command protocol"
status: done
resolution: completed
priority: medium
epic: EPIC-087
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0330, TASK-0370, TASK-0373]
duplicate_of: null
references: [crates/studyfrog-ui/src/control_words/appearance.rs, crates/studyfrog-ui/src/model/ui_language.rs, docs/decisions/DEC-0081-close-the-script-font-spike-and-drop-the-native-review-gate.md]
commits: [f2e4b479, 3b36a0c6]
pull_requests: []
labels: [localization, tooling, control]
created: 2026-12-19
updated: 2026-12-19
---

# STORY-0332: Switch the interface language through the ctl command protocol

## User story

As an owner or agent checking the translations, I want `studyfrog ctl` to switch the interface language of the running
window, so that I can capture each language's screens and check the draft catalogues (DEC-0081) without using the
Settings screen by hand.

## Acceptance criteria

- [x] Given a running window, when `studyfrog ctl appearance language TAG` is sent with a language in the catalogue
      (for example `de`), then the window shows that language on the next frame, the setting is saved, and the reply
      names the language in effect.
- [x] Given `studyfrog ctl appearance language auto`, then the language follows the operating system again, and the
      reply says so.
- [x] Given a tag that is not in the catalogue, when it is sent, then it is refused with the reason and the list of
      available languages, as the other `appearance` settings are.
- [x] The command is classed as a write in the policy and listed in `ctl help`.
- [x] Checked in a running window: switching to `de` and back to `en` changes the Settings screen text both ways, and
      a screenshot of each is taken with the existing capture harness.

## Notes

- Checked 2026-12-19 in a running window (1600x900, scratch home): `de` and `en` change the Settings text both ways;
  screenshots of Settings in each language are in the session scratchpad (not committed). Unknown tag refused with the
  choice list (auto and the 33 catalogue languages). The `auto` command is checked live (2026-12-19, after `de`): the reply is
  `follows_system: true, language: null`, and `en` switches back with `follows_system: false`.
- Findings from the check, not in this story's scope: Vietnamese `Tiếng Việt` shows missing-glyph boxes for some letters
  (the bundled egui font lacks them; relevant to TASK-0374); the German draft leaves the Theme and Size sections in English
  (appearance strings not migrated, TASK-0373); "Dismiss diary hint" stays English in German (key missing from the draft).

- Proposed word: `appearance language TAG|auto`, following `appearance theme|density|text|accent`
  (`crates/studyfrog-ui/src/control_words/appearance.rs`). The language picker already exists in
  `crates/studyfrog-ui/src/model/ui_language.rs`; this story only adds the command.
- The draft translations (commit `9ec380b9`) are what the check shows; their unreviewed status does not block the check.
- Owner feedback 2026-12-19: (1) the picker must stretch across the card. Fixed: the cells are equal-width columns
  across the card, not wrapped at the reading measure; a layout test checks the widths. (2) The language should change
  the whole application. Not yet: only the catalogue keys change (259 keys), and about 1,241 UI strings are still
  literal text in the views. Migrating them is TASK-0373 and the rest of EPIC-087; this story covers the command and
  the picker.
