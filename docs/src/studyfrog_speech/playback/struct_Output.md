# `Output`

- **Kind:** struct
- **Crate:** `studyfrog_speech`
- **Source:** `src/playback.rs:22`
- **Visibility:** `pub`

## Purpose

The mixer of one audio output, and the player that plays the current clip.

Each clip gets a fresh player: dropping the old one stops its audio without waiting for it, and a new player has
no stop flag to wait on. `_device` keeps the OS audio stream open when there is one.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
