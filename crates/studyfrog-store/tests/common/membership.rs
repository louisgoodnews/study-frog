//! Helpers for the membership tests: stack references written into card files.

use std::path::Path;

use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

use super::vault::{card, note, stack, write};

/// The ULID text of a numeric test id.
pub fn id(n: u128) -> String {
    format_ulid(Uid(n))
}

/// A card that sits in `a/` and is referenced by the given stacks.
pub fn referencing(n: u128, by: &[u128]) -> String {
    let list: Vec<String> = by.iter().map(|b| id(*b)).collect();
    card(n, "C", "q", "a").replace(
        "kind: card\n",
        &format!("kind: card\nreferenced_by: [{}]\n", list.join(", ")),
    )
}

/// Stacks `a` and `b`, a card in `a` referencing the stacks in `by`, and a loose note.
pub fn vault(dir: &Path, by: &[u128]) {
    write(dir, "a/_stack.md", &stack(1, "A"));
    write(dir, "b/_stack.md", &stack(2, "B"));
    write(dir, "a/c.md", &referencing(10, by));
    write(dir, "b/d.md", &card(11, "D", "q", "a"));
    write(dir, "loose.md", &note(12, "Loose", "x"));
}
