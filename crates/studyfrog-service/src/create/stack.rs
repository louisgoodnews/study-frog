//! Creating a stack: a new folder named after its title, holding a `_stack.md`.

use studyfrog_md::doc::{Doc, StackDoc};
use studyfrog_md::render::render_doc;
use studyfrog_store::stackmap::STACK_FILE;

use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::check::{check_title, render_error};
use super::ids::{IdSource, meta};
use super::names::{slug, unique_name};
use super::write::{refresh, write_new};

/// Create a stack: a new top-level folder named after the title, with a `_stack.md`.
pub fn create_stack(
    session: &mut VaultSession,
    title: &str,
    ids: IdSource,
) -> Result<VaultInfo, ServiceError> {
    check_title(title)?;
    let folder = unique_name(&slug(title), "", |n| session.root.join(n).exists());
    let doc = Doc::Stack(StackDoc {
        meta: meta(title, &[], ids),
        description: String::new(),
        body: String::new(),
        extra: Vec::new(),
    });
    let doc = crate::item_keys::with_new_key(&session.conn, doc)?;
    let text = render_doc(&doc).map_err(render_error)?;
    write_new(&session.root.join(&folder).join(STACK_FILE), &text)?;
    refresh(session)
}
