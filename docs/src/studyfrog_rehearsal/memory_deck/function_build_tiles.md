# `build_tiles`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/memory_deck.rs:55`
- **Visibility:** `pub`

## Purpose

Build the tiles for the first `pairs` usable cards (each gives a front and a back tile), shuffled
by `seed`. A pair id is the card's position in the deck. Cards with an empty front or back are
skipped. Returns no tiles when `pairs` is zero.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
