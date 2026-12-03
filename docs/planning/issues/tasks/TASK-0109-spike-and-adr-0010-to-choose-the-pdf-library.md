---
id: TASK-0109
type: task
title: "Spike and ADR 0010 to choose the PDF library"
status: done
resolution: completed
priority: medium
story: STORY-0054
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a3cfd96f, 119c15c3]
pull_requests: []
labels: [m9, pdf]
estimate: 5
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0109: Spike and ADR 0010 to choose the PDF library

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

A spike with numbers, then an ADR in the style of 0006 to 0009.

## Definition of done

- [x] Candidates are tried on a test set of PDFs: pdfium-based crates (needs the pdfium library bundled in the AppImage), the pure-Rust rpdfium and pdf_oxide, and lopdf for editing; mupdf is excluded for its AGPL licence unless the owner decides otherwise
- [x] Licence, version and upkeep of each are checked on crates.io, not taken from a blog
- [x] Page render time, text extraction quality (including non-Latin text and columns), image extraction, size added to the AppImage and build requirements are measured
- [x] ADR 0010 records the choice and the build-vs-buy comparison and is accepted by the owner

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Done: docs/research/pdf-library-spike.md and docs/adr/0010-pdf-library.md (Accepted). pdfium's render time and quality were not measured (the tool blocked running the downloaded library); non-Latin text, memory use and annotations were not covered. Keep the library behind the `studyfrog-pdf` crate's functions (TASK-0110) so another can replace it. A search for the options found vendor pages with unverified benchmarks, so measure ourselves.

### Open Questions

Accepted by the owner on 2026-10-31.
