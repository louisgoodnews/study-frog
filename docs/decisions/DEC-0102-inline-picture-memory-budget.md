# DEC-0102: The inline picture memory budget

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-240 (docs/research/epic-093-memory-budget.md), at the owner's request that research agents decide.
- **Items affected:** EPIC-093 (criterion 4, memory budget)
- **ADR:** none.

## Decision

- Each picture is decoded to fit 1600 × 1600 texels. Pictures are never upscaled.
- A picture whose header declares more than 24 megapixels is refused.
- One picture uses at most about 9.8 MiB of texture.
- One card uses at most 32 MiB of pictures.
- One least-recently-used picture cache is bounded at 64 MiB. The CPU copy is dropped after upload.
- On the reference machine (DEC-0096), pictures add at most 160 MiB above the baseline.

## Basis

The limits are conventions combined with arithmetic. The code today decodes every picture at full size: `draw_image` passes a size hint that egui_extras ignores, and the egui decode and texture caches are never evicted. The fix is the decode-size rule above.

## Consequences

- The decode-size rule and the cache bound are implemented under EPIC-093, after the first slices.
- The figures are confirmed or changed by a measurement on the owner's machine: decode peak, cache bytes and frame time. The owner's RAM is not recorded in `machine.txt`, so the figure is stated as an increase over baseline.
