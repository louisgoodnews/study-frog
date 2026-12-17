# `apca_lc`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/color_science/rest.rs:78`
- **Visibility:** `pub`

## Purpose

The APCA lightness contrast `Lc` of `text` on `bg`: positive for dark text on a light background, negative
for light text on a dark one, about -108 to 106; 0 when the contrast is too low to count (|Lc| under 10).
Read its size: 90 is preferred for body text, 75 the least for body text, 60 for other content text, 45 for
large text and icons, 15 the least for a divider that should be seen.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
