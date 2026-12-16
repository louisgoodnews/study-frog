//! Finds the item or stack a command names: by ULID, by key, or by folder.

use studyfrog_core::uid::Uid;

use crate::state::State;

/// The item `name` (a ULID or a key such as `FLASHCARD_12`) stands for. Keys are looked up in the
/// library list, which is loaded once the library was shown (`nav library` or `query`).
pub fn resolve_item(state: &State, name: &str) -> Result<Uid, String> {
    if let Some(uid) = studyfrog_md::ulid::parse_ulid(name) {
        return Ok(uid);
    }
    let by_key = state.library.items.iter().find(|i| {
        i.row
            .key
            .as_deref()
            .is_some_and(|k| k.eq_ignore_ascii_case(name))
    });
    let stack = state.vault.as_ref().and_then(|v| {
        v.overview.stacks.iter().find(|s| {
            s.key
                .as_deref()
                .is_some_and(|k| k.eq_ignore_ascii_case(name))
        })
    });
    by_key
        .map(|i| i.uid)
        .or(stack.map(|s| s.uid))
        .ok_or_else(|| {
            format!(
                "no item {name}: give a ULID, or a key once the library was loaded (nav library)"
            )
        })
}

/// The stack in `folder`, which must exist.
pub fn resolve_stack(state: &State, folder: &str) -> Result<Uid, String> {
    let vault = state.vault.as_ref().ok_or("no vault is open")?;
    let folder = folder.trim_matches('/');
    vault
        .overview
        .stacks
        .iter()
        .find(|s| s.folder == folder)
        .map(|s| s.uid)
        .ok_or_else(|| format!("no stack in folder {folder}"))
}
