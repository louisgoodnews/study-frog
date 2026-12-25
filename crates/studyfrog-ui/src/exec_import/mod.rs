//! Performing the import effects: read the file, run the extension, write the cards.
use crate::exec::Worker;
use crate::import_ui::ImportOutcome;
use crate::msg::{Msg, MsgImport};

use studyfrog_ext::types::ImportedCard;
use studyfrog_service::create::{IdSource, fresh_id_source};
use studyfrog_service::import::import_cards;
use studyfrog_service::session::ServiceError;
use studyfrog_service::track::track_cards;

mod image;
mod item;
mod picture_edit;
mod sources;

pub use image::add_image;
pub use item::{create, create_item};
pub use picture_edit::{annotate_picture, edit_picture};
pub use sources::{from_card_type, import_file, pick_file};

/// Fresh ids seeded from the time `now_ns`, in nanoseconds since the Unix epoch.
fn ids(now_ns: i64) -> Result<IdSource, ServiceError> {
    fresh_id_source(u64::try_from(now_ns / 1_000_000).unwrap_or(0))
}

/// Write cards into a stack and report; `Msg::Import(MsgImport::Imported)` either way.
fn write(w: &mut Worker, folder: &str, cards: &[ImportedCard], now_ns: i64) -> Msg {
    let Some(session) = &mut w.session else {
        return Msg::Import(MsgImport::Imported(Err(crate::view::help::tr(
            "ui-exec-no-vault",
        ))));
    };
    let result = ids(now_ns)
        .and_then(|ids| {
            let (info, report) = import_cards(session, folder, cards, ids)?;
            track_cards(session, &info, (folder, &report.titles), ids);
            Ok((info, report))
        })
        .map(|(info, report)| ImportOutcome { info, report })
        .map_err(|e| e.to_string());
    Msg::Import(MsgImport::Imported(result))
}
