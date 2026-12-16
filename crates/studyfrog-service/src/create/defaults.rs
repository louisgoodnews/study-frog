//! Defaults for new items: the priority and difficulty a new item starts with.

use studyfrog_md::doc::Doc;

/// The priority and difficulty a new card, note or question starts with unless the user chose others.
pub(crate) fn with_new_defaults(doc: Doc) -> Doc {
    use studyfrog_md::extra::{extra_value, with_extra};
    if matches!(doc, Doc::Stack(_)) {
        return doc;
    }
    let mut doc = doc;
    for (key, default) in [("priority", "medium"), ("difficulty", "difficult")] {
        if extra_value(&doc, key).is_none() {
            doc = with_extra(&doc, key, Some(default));
        }
    }
    doc
}
