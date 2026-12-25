# DEC-0136: Use `ttf-parser` with bundled Noto Sans for image text annotations

- **Status:** accepted
- **Date:** 2026-12-24
- **Decided by:** `EPIC-094` slice 4 implementation decision (updating `DEC-0105` and `docs/research/epic-094-annotations.md`)
- **Items affected:** `EPIC-094` (image editor, slice 4, annotations), `DEC-0105`, `docs/research/epic-094-annotations.md`
- **ADR:** none

## Question

[DEC-0105](DEC-0105-annotations-are-burned-into-a-copy.md) burned box and arrow annotations into a new copy in `assets/`, while deferring text annotations until a font rasterisation crate was chosen without adding unnecessary dependency weight (per [the slice 4 research note](../research/epic-094-annotations.md)). Should `EPIC-094` slice 4 add `ab_glyph` or reuse a font parser already present in `Cargo.lock`?

## Decision

1. Use `ttf-parser` (`0.25.1`, already present in `Cargo.lock`) in `studyfrog-service` (`Cargo.toml` workspace dependency `ttf-parser = "0.25"`) together with the already-bundled `assets/fonts/NotoSans-Regular.ttf` (`include_bytes!`).
2. Render text marks (`Mark::Text { at, text }`) in pure safe Rust (`crates/studyfrog-service/src/image_marks/{text,outline,raster}.rs`, zero `unsafe`) by parsing outlines via `ttf_parser::Face` + `OutlineBuilder` (`move_to`, `line_to`, `quad_to`, `curve_to`, `close`) and filling contours via 4x vertical supersampled non-zero winding scanline coverage.
3. Skip empty text and glyphs outside `NotoSans-Regular.ttf` coverage without panicking, keeping `DEC-0105`'s burned-in relative-coordinate copy model and setting explicit JPEG quality `92` for annotated copies.

## Reasons

- **Zero new lockfile entries:** `ttf-parser` `0.25.1` was already resolved in `Cargo.lock` (used transitively by the workspace's text stack), avoiding new crates or supply-chain additions unlike `ab_glyph` or `imageproc`.
- **Zero extra font assets:** Reusing `assets/fonts/NotoSans-Regular.ttf` adds no binary size overhead for fonts.
- **Reversibility & safety:** Pure safe Rust (`#![forbid(unsafe_code)]`) isolated in `studyfrog-service/src/image_marks/`.

## Consequences

- Updates [DEC-0105](DEC-0105-annotations-are-burned-into-a-copy.md) and [docs/research/epic-094-annotations.md](../research/epic-094-annotations.md): text annotations are shipped in `EPIC-094` slice 4 using `ttf-parser` + `NotoSans-Regular.ttf` rather than deferred or backed by `ab_glyph`.
- Non-Latin scripts outside `NotoSans-Regular.ttf` are gracefully skipped when burning text marks onto an image copy unless additional fallback fonts are wired later.
