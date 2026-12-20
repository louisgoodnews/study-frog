//! Pictures that items name in their text, added to an export when the export's own folders do not hold
//! them. A stack's export collects only the files under the stack's folder, but its pictures live in
//! `assets/`, so without this the exported items would lose their pictures.

use std::fs;
use std::path::Path;

use studyfrog_md::occlusion::images_in;

use super::*;
use crate::pdf_export_doc::paths::resolve_image_file;

/// Adds the pictures that `items` name in their text or answer to `files`, skipping any already there.
/// A name that does not resolve to a file in the vault is left out, as a missing picture is shown.
pub(super) fn add_referenced_pictures(
    root: &Path,
    items: &[XItem],
    files: &mut Vec<(String, Vec<u8>)>,
) {
    let names = items
        .iter()
        .flat_map(|i| [i.text.as_str(), i.answer.as_str()])
        .flat_map(images_in);
    for name in names {
        if files.len() >= MAX_FILES {
            break;
        }
        let Some(rel) = resolve_image_file(root, &name) else {
            continue;
        };
        if files.iter().any(|(p, _)| *p == rel) {
            continue;
        }
        if let Ok(bytes) = fs::read(root.join(&rel)) {
            files.push((rel, bytes));
        }
    }
}
