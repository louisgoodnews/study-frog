//! Creating one item: the file (or folder) for it, the references it starts with, and one reindex.

use studyfrog_md::extra::with_extra;
use studyfrog_md::refs::with_references;
use studyfrog_md::render::render_doc;
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::overview::load_overview;
use studyfrog_store::stackmap::STACK_FILE;

use crate::create::{
    IdSource, check_title, invalid, refresh, render_error, slug, unique_name, with_new_defaults,
    write_new,
};
use crate::create_choice::answer_type_agrees;
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::build::{doc_of, with_choices, with_item_hint};
use super::checks::{parent_dir, title_of};
use super::types::{Created, NewItem, NewKind};

/// Create the item as a new file (or folder) and reindex once.
pub fn create_item(
    session: &mut VaultSession,
    item: &NewItem<'_>,
    ids: IdSource,
) -> Result<(VaultInfo, Created), ServiceError> {
    create_item_with_extra(session, item, ids, &[])
}

/// Create the item as a new file (or folder), attach extra front-matter keys, and reindex once.
pub fn create_item_with_extra(
    session: &mut VaultSession,
    item: &NewItem<'_>,
    ids: IdSource,
    extra: &[(&str, &str)],
) -> Result<(VaultInfo, Created), ServiceError> {
    let title = title_of(item)?;
    check_title(&title)?;
    answer_type_agrees(item)?;
    if item.source.is_some_and(|s| s.contains(['"', '\n'])) {
        return Err(invalid(
            "the source of an item cannot contain quotes or line breaks",
        ));
    }
    if item.kind != NewKind::Stack && item.kind != NewKind::Note && item.parent.is_none() {
        return Err(invalid("choose the stack it goes into"));
    }
    let base = match item.parent {
        Some(folder) => parent_dir(session, folder)?,
        None => session.root.clone(),
    };
    let doc = with_extra(
        &with_item_hint(
            with_choices(with_new_defaults(doc_of(item, &title, ids)?), item),
            item,
        ),
        "source",
        item.source.map(|s| format!("\"{s}\"")).as_deref(),
    );
    let doc = extra.iter().try_fold(doc, |acc, &(key, value)| {
        if value.contains(['\n', '\r']) {
            return Err(invalid("extra metadata cannot contain line breaks"));
        }
        Ok(with_extra(&acc, key, Some(value)))
    })?;
    let doc = if let Some(also) = item.also_in.filter(|s| !s.is_empty()) {
        let stacks = load_overview(&session.conn)
            .map_err(ServiceError::Store)?
            .stacks;
        if let Some(target) = stacks.iter().find(|s| s.folder == also) {
            if item.parent != Some(also) {
                let id = format_ulid(target.uid);
                with_references(&doc, &[id])
            } else {
                doc
            }
        } else {
            doc
        }
    } else {
        doc
    };
    let doc = crate::item_keys::with_new_key(&session.conn, doc)?;
    let uid = studyfrog_md::doc::doc_meta(&doc).uid;
    let text = render_doc(&doc).map_err(render_error)?;
    let rel_of = |name: &str| match item.parent {
        Some(folder) => format!("{folder}/{name}"),
        None => name.to_owned(),
    };
    let path = if item.kind == NewKind::Stack {
        let folder = unique_name(&slug(&title), "", |n| base.join(n).exists());
        write_new(&base.join(&folder).join(STACK_FILE), &text)?;
        format!("{}/{STACK_FILE}", rel_of(&folder))
    } else {
        let name = unique_name(&slug(&title), ".md", |n| base.join(n).exists());
        write_new(&base.join(&name), &text)?;
        rel_of(&name)
    };
    Ok((
        refresh(session)?,
        Created {
            title,
            path,
            uid: Some(uid),
        },
    ))
}
