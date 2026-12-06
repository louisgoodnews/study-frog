//! Named destinations and the name trees they are kept in, for links that point at a page.

use lopdf::{Dictionary, Document, Object, ObjectId};

use crate::doc::text_string;

/// Deepest name tree followed when looking for a named destination.
const MAX_TREE_DEPTH: usize = 6;

/// Follow an indirect reference; `None` when it does not resolve.
pub(crate) fn deref<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Object> {
    doc.dereference(o).ok().map(|(_, o)| o)
}

/// The dictionary behind an object, following references.
pub(crate) fn dict_of<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Dictionary> {
    deref(doc, o)?.as_dict().ok()
}

/// The text of a name or a text string, `None` for other objects.
pub(crate) fn name_text(o: &Object) -> Option<String> {
    match o {
        Object::Name(n) => Some(String::from_utf8_lossy(n).into_owned()),
        Object::String(s, _) => Some(text_string(s)),
        _ => None,
    }
}

/// The destination array `[page /Fit ...]` of a named destination, searched in the catalog's `Dests`
/// dictionary and in the `Names` tree.
fn named<'a>(doc: &'a Document, name: &str) -> Option<&'a Object> {
    let catalog = doc.catalog().ok()?;
    let old = catalog.get(b"Dests").ok().and_then(|o| dict_of(doc, o));
    if let Some(Ok(found)) = old.map(|d| d.get(name.as_bytes())) {
        return Some(found);
    }
    let root = catalog.get(b"Names").ok().and_then(|o| dict_of(doc, o))?;
    let tree = root.get(b"Dests").ok().and_then(|o| dict_of(doc, o))?;
    in_tree(doc, tree, name, 0)
}

/// Find a named destination in a name tree, descending through `Kids` up to a fixed depth.
fn in_tree<'a>(
    doc: &'a Document,
    node: &'a Dictionary,
    name: &str,
    depth: usize,
) -> Option<&'a Object> {
    if depth > MAX_TREE_DEPTH {
        return None;
    }
    if let Some(names) = node
        .get(b"Names")
        .ok()
        .and_then(|o| deref(doc, o))
        .and_then(|o| o.as_array().ok())
    {
        let at = names
            .chunks(2)
            .find(|p| p.first().and_then(name_text).as_deref() == Some(name))?;
        return at.get(1);
    }
    let kids = node
        .get(b"Kids")
        .ok()
        .and_then(|o| deref(doc, o))
        .and_then(|o| o.as_array().ok())?;
    kids.iter()
        .filter_map(|k| dict_of(doc, k))
        .find_map(|k| in_tree(doc, k, name, depth + 1))
}

/// The page a destination leads to (0-based).
pub(crate) fn dest_page(doc: &Document, dest: &Object, order: &[ObjectId]) -> Option<usize> {
    let dest = deref(doc, dest)?;
    let resolved = match dest {
        Object::Name(_) | Object::String(..) => deref(doc, named(doc, &name_text(dest)?)?)?,
        other => other,
    };
    let array = match resolved {
        Object::Dictionary(d) => deref(doc, d.get(b"D").ok()?)?.as_array().ok()?,
        other => other.as_array().ok()?,
    };
    let target = array.first()?.as_reference().ok()?;
    order.iter().position(|id| *id == target)
}
