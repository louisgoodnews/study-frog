---
id: TASK-0374
type: task
title: "Prove right-to-left and complex-script rendering in an egui window, and measure font size before any RTL or CJK story"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0370]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0052-translation-catalogue-format.md]
commits: []
pull_requests: []
labels: [localization, spike]
created: 2026-12-07
updated: 2026-12-09
---

# TASK-0374: Prove right-to-left and complex-script rendering in an egui window, and measure font size before any RTL or CJK story

## Description

A hard gate for the Arabic-script, Hebrew, Devanagari, Bengali, Thai and CJK stories (research sections 3 and 9.2).
Facts from the research that this spike must confirm or refute in a real window, not in theory:

- egui 0.37 (epaint 0.37.0) bundles no glyphs for those scripts (measured: 0% of the sampled code points in
  Ubuntu-Light and Hack).
- epaint shapes text with harfrust, so joining and reordering inside a run may work once a font is present.
- epaint has no bidi reordering pass (TODO in `unicode.rs`). A right-to-left sentence is expected to show words in the
  wrong order.

The spike: load one Noto font per script (OFL 1.1, file size recorded) with `FontDefinitions`, render one Arabic
sentence, one Hebrew sentence, one Devanagari, one Thai and one Chinese line, and test a reorder pass built on
`unicode-bidi` (already in `Cargo.lock`, 0.3.18) before the text reaches egui. Record: whether the glyphs show, whether
words are in the right order, and the binary and memory cost of each font.

## Definition of done

- [ ] A throwaway example (not merged into product code) renders the five scripts; a screenshot of each is attached to
      the task Notes (path in the repo's docs, or in the commit)
- [ ] The word order of the Arabic and Hebrew lines is recorded as right or wrong, with and without the `unicode-bidi`
      pass
- [ ] Each font file's size, its licence file (OFL) and its download source are recorded; a Windows system font is not
      bundled, and the note says why
- [ ] The binary size and start-up memory with and without the fonts are measured on the reference machine
- [ ] A recommendation goes to the owner: which scripts ship in the first release, and whether the reorder pass is our
      code or a crate (P10 comparison in Notes)
- [ ] CHANGELOG.md is not required (spike); the Notes section names the result

## Resolution

When closed: the screenshots, the sizes, and the recommendation. When dropped: why.

## Notes

- Do not change product code in this task; the spike lives in a scratch example that is not committed.
- Persian and Urdu need extra glyphs beyond Noto Sans Arabic; check Urdu separately if it is in scope.
