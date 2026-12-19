---
id: STORY-0332
type: story
title: "Switch the interface language through the ctl command protocol"
status: backlog
resolution: null
priority: medium
epic: EPIC-087
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0330, TASK-0370, TASK-0373]
duplicate_of: null
references: [crates/studyfrog-ui/src/control_words/appearance.rs, crates/studyfrog-ui/src/model/ui_language.rs, docs/decisions/DEC-0081-close-the-script-font-spike-and-drop-the-native-review-gate.md]
commits: []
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

- [ ] Given a running window, when `studyfrog ctl appearance language TAG` is sent with a language in the catalogue
      (for example `de`), then the window shows that language on the next frame, the setting is saved, and the reply
      names the language in effect.
- [ ] Given `studyfrog ctl appearance language auto`, then the language follows the operating system again, and the
      reply says so.
- [ ] Given a tag that is not in the catalogue, when it is sent, then it is refused with the reason and the list of
      available languages, as the other `appearance` settings are.
- [ ] The command is classed as a write in the policy and listed in `ctl help`.
- [ ] Checked in a running window: switching to `de` and back to `en` changes the Settings screen text both ways, and
      a screenshot of each is taken with the existing capture harness.

## Notes

- Proposed word: `appearance language TAG|auto`, following `appearance theme|density|text|accent`
  (`crates/studyfrog-ui/src/control_words/appearance.rs`). The language picker already exists in
  `crates/studyfrog-ui/src/model/ui_language.rs`; this story only adds the command.
- The draft translations (commit `9ec380b9`) are what the check shows; their unreviewed status does not block the check.
