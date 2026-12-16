# `track_cards`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/track/cards.rs:25`
- **Visibility:** `pub`

## Purpose

Board cards for cards made outside the Create dialog (an import or the library's card form). The
first [`MAX_BOARD_CARDS_PER_IMPORT`] get a card each and the rest one summary card, so a big import
does not bury the board. Returns what could not be added, in words.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
