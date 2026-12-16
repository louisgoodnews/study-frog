//! Creating a note file in the vault, with its title and an empty body.
use std::fs;

use studyfrog_core::meta::Meta;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::{Doc, NoteDoc};
use studyfrog_md::render::render_doc;
use studyfrog_service::create::slug;
use studyfrog_service::session::{VaultInfo, VaultSession, vault_info};

/// Create a note file with a title and an empty body in the folder, and report the vault info.
pub(super) fn create_note(
    session: &mut VaultSession,
    folder: &str,
    title: &str,
    now_ns: i64,
) -> Result<VaultInfo, String> {
    let now_ms = now_ns / 1_000_000;
    let file_slug = slug(title);
    let filename = format!("{file_slug}.md");
    let rel_path = if folder.is_empty() {
        filename
    } else {
        format!("{folder}/{filename}")
    };
    let target = session.root.join(&rel_path);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let doc = Doc::Note(NoteDoc {
        meta: Meta {
            title: title.to_owned(),
            uid: Uid(0),
            tags: Vec::new(),
            aliases: Vec::new(),
            created: Some(UnixMs(now_ms)),
            updated: Some(UnixMs(now_ms)),
        },
        rehearse_title: false,
        body: String::new(),
        extra: Vec::new(),
    });
    let rendered = render_doc(&doc).map_err(|e| e.to_string())?;
    fs::write(&target, rendered).map_err(|e| e.to_string())?;
    vault_info(&session.root, &session.conn).map_err(|e| e.to_string())
}
