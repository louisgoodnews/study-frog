//! Keeping a contrastive drill's distinction: as a hint on each item or as one comparison note that links
//! them. Both replace what an earlier save of the same items wrote, and both can be undone.

use std::fs;

use studyfrog_core::uid::Uid;
use studyfrog_md::render::render_doc;

use crate::bulk::Snapshot;
use crate::contrast::{ContrastTarget, answer_mut, check_size, hint_line, titles, with_hint};
use crate::create::{IdSource, refresh, render_error, write_new};
use crate::document::load_document;
use crate::session::{ServiceError, VaultInfo, VaultSession};

use self::note::note;

mod note;

/// The files a save touched: path and the text before (`None`: new).
type Touched = Vec<(String, Option<String>)>;

/// The front-matter key of a comparison note: the ids of the items it compares, sorted.
pub const COMPARES_FIELD: &str = "compares";

/// What a save did.
#[derive(Debug, Clone, PartialEq)]
pub struct ContrastSaved {
    /// The vault after reindexing.
    pub info: VaultInfo,
    /// The files written (vault-relative).
    pub written: Vec<String>,
    /// How to take it back.
    pub undo: Snapshot,
}

/// Turns an I/O error on a path into a service error that names the path.
fn io(path: &str, e: &std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{path}: {e}"))
}

/// Loads the documents at the given ids and works out the hints touched by the given text.
fn hints(s: &VaultSession, uids: &[Uid], text: &str) -> Result<Touched, ServiceError> {
    let loaded = uids
        .iter()
        .map(|u| load_document(s, *u))
        .collect::<Result<Vec<_>, _>>()?;
    let names = titles(&loaded.iter().map(|l| l.doc.clone()).collect::<Vec<_>>());
    let mut undo = Vec::new();
    for (i, mut l) in loaded.into_iter().enumerate() {
        let others: Vec<String> = names
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, t)| t.clone())
            .collect();
        let old = fs::read_to_string(s.root.join(&l.path)).map_err(|e| io(&l.path, &e))?;
        let Some(answer) = answer_mut(&mut l.doc) else {
            return Err(ServiceError::Invalid(format!(
                "{} cannot take a hint",
                l.path
            )));
        };
        *answer = with_hint(answer, &hint_line(&others, text));
        write_new(
            &s.root.join(&l.path),
            &render_doc(&l.doc).map_err(render_error)?,
        )?;
        undo.push((l.path, Some(old)));
    }
    Ok(undo)
}

/// Keep `text` as the distinction of the items `uids` (2 to 4), then reindex once.
pub fn save_contrast(
    s: &mut VaultSession,
    uids: &[Uid],
    text: &str,
    target: ContrastTarget,
    ids: IdSource,
) -> Result<ContrastSaved, ServiceError> {
    check_size(uids.len())?;
    if text.trim().is_empty() {
        return Err(ServiceError::Invalid(
            "write the distinction first".to_owned(),
        ));
    }
    let undo = match target {
        ContrastTarget::Hints => hints(s, uids, text)?,
        ContrastTarget::Note => note(s, uids, text, ids)?,
    };
    Ok(ContrastSaved {
        info: refresh(s)?,
        written: undo.iter().map(|(p, _)| p.clone()).collect(),
        undo: Snapshot(undo),
    })
}
