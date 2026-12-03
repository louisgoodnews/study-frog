# `calculate_effective_priority`

- **Kind:** function
- **Crate:** `studyfrog_srs`
- **Source:** `src/priority_slice.rs:44`
- **Visibility:** `pub`

## Purpose

Calculates the effective priority for an item combining priority, retrievability, and familiarity.

Formula:
`EffectivePriority = w_p * priority + w_r * (1.0 - retrievability) + w_f * (1.0 - familiarity)`

- `priority`: normalized user priority in `[0.0, 1.0]` (0.0 = lowest, 1.0 = highest)
- `retrievability`: estimated retention probability `R(t)` in `[0.0, 1.0]` (lower retention means higher urgency: `1 - R(t)`)
- `familiarity`: maturity/familiarity score `F(c)` in `[0.0, 1.0]` (lower familiarity means newer card / higher urgency: `1 - F(c)`)

All inputs and final score are clamped to `[0.0, 1.0]`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
