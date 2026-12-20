# DEC-0105: Annotations are burned into a new copy of the picture

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-251 (docs/research/epic-094-annotations.md), at the owner's request that research agents decide.
- **Items affected:** EPIC-094 (image editor, slice 4, annotations)
- **ADR:** none.

## Decision

Annotations are burned into a new copy of the picture in `assets/`, with a content-hashed name. No sidecar file is kept. The Markdown keeps its old reference until the user takes the copy, and the original is never written.

Marks are boxes, arrows and text, in relative coordinates from 0 to 1, with a fixed style, validated in the service.

## Reasons

- Export, PDF export and rename handling only carry pictures that Markdown names. A sidecar would need extra work in each of them.
- Burned-in marks reach every reader with no new path.

## Consequences

- Marks cannot be re-edited. Re-editing starts from the original picture.
- Text marks need a font. No new text crate is added for slice 4: shapes only. A text crate needs its own decision.
- The JPEG quality stays at the image crate's default until the owner's measurement says otherwise.
