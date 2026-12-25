//! Importing cards from a file the user picked, or from the source text of a card type.
use std::path::Path;

use studyfrog_ext::registry::{find_card_type, importable_extensions, importer_for_file};
use studyfrog_ext::types::{Faces, ImportedCard};

use super::write;
use crate::exec::Worker;
use crate::msg::{Msg, MsgImport};
use crate::view::help::tr_args;

/// Ask for a file an importer can read.
pub fn pick_file(w: &Worker) -> Msg {
    let extensions = importable_extensions(&w.registry);
    Msg::Import(MsgImport::ImportFilePicked(
        w.file_picker
            .and_then(|pick| pick(&extensions))
            .map(|p| p.display().to_string()),
    ))
}

/// Read `path`, convert it with the importer for its extension, and write the cards.
pub fn import_file(w: &mut Worker, folder: &str, path: &str, now_ns: i64) -> Msg {
    let name = Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path);
    let Some(importer) = importer_for_file(&w.registry, name).copied() else {
        let known = importable_extensions(&w.registry).join(", ");
        return Msg::Import(MsgImport::Imported(Err(tr_args(
            "ui-exec-import-unknown-ext",
            &[("known", &known)],
        ))));
    };
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => return Msg::Import(MsgImport::Imported(Err(format!("{path}: {e}")))),
    };
    match (importer.import)(&text) {
        Ok(cards) => write(w, folder, &cards, now_ns),
        Err(e) => Msg::Import(MsgImport::Imported(Err(format!("{}: {e}", importer.name)))),
    }
}

/// Expand one source text with a card type and write the cards.
pub fn from_card_type(
    w: &mut Worker,
    folder: &str,
    type_id: &str,
    source: &str,
    now_ns: i64,
) -> Msg {
    let Some(card_type) = find_card_type(&w.registry, type_id).copied() else {
        return Msg::Import(MsgImport::Imported(Err(tr_args(
            "ui-exec-import-no-card-type",
            &[("id", type_id)],
        ))));
    };
    match (card_type.expand)(source) {
        Ok(faces) => {
            let cards: Vec<ImportedCard> = faces
                .into_iter()
                .map(|Faces { front, back }| ImportedCard {
                    front,
                    back,
                    ..ImportedCard::default()
                })
                .collect();
            write(w, folder, &cards, now_ns)
        }
        Err(e) => Msg::Import(MsgImport::Imported(Err(format!("{}: {e}", card_type.name)))),
    }
}
