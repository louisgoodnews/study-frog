//! Stack folders an import needs before its items are written.

use studyfrog_md::doc::{Doc, StackDoc};
use studyfrog_md::render::render_doc;
use studyfrog_store::stackmap::STACK_FILE;

use crate::create::{IdSource, meta, render_error, write_new};
use crate::import::nth;
use crate::session::{ServiceError, VaultSession};
use crate::xfer_model::Bundle;

/// Create a stack file for each folder on the way to `folder` that does not have one yet.
pub(crate) fn ensure_stacks(
    session: &VaultSession,
    folder: &str,
    b: &Bundle,
    ids: IdSource,
    n: &mut usize,
) -> Result<(), ServiceError> {
    let mut upto = String::new();
    for part in folder.split('/').filter(|p| !p.is_empty()) {
        upto = if upto.is_empty() {
            part.to_owned()
        } else {
            format!("{upto}/{part}")
        };
        let file = session.root.join(&upto).join(STACK_FILE);
        if file.is_file() {
            continue;
        }
        let info = b.stacks.iter().find(|s| s.folder == upto);
        let title = info.map_or_else(|| part.to_owned(), |s| s.title.clone());
        *n += 1;
        let doc = Doc::Stack(StackDoc {
            meta: meta(&title, &[], nth(ids, 10_000 + *n)),
            description: info.map_or_else(String::new, |s| s.description.clone()),
            body: String::new(),
            extra: Vec::new(),
        });
        let doc = crate::item_keys::with_new_key(&session.conn, doc)?;
        write_new(&file, &render_doc(&doc).map_err(render_error)?)?;
    }
    Ok(())
}
