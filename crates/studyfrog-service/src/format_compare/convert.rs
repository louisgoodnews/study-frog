//! Converting a card into a question, or a question into a card, and logging the conversion (STORY-0329). The
//! conversion is pure (`studyfrog-core`); this only writes its log row, in the same deck and run as the rating.

use rusqlite::Connection;
use studyfrog_core::convert::{card_to_question, question_to_card};
use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::items::{Card, Question};
use studyfrog_core::uid::Uid;
use studyfrog_store::error::StoreError;
use studyfrog_store::format_fit::{Conversion, insert_conversion};
use studyfrog_store::format_fit_presented::item_folder;

/// Convert a card into a question and log the conversion with its deck, item, formats, run and time.
pub fn convert_card_logged(
    conn: &Connection,
    folder: &str,
    run: Option<Uid>,
    card: Card,
    now_ms: i64,
) -> Result<Question, StoreError> {
    let item = card.meta.uid;
    let question = card_to_question(card);
    insert_conversion(
        conn,
        &Conversion {
            folder,
            item,
            from: FitFormat::Card,
            to: FitFormat::Question,
            run,
            now_ms,
        },
    )?;
    Ok(question)
}

/// Convert a question into a card and log the conversion with its deck, item, formats, run and time.
pub fn convert_question_logged(
    conn: &Connection,
    folder: &str,
    run: Option<Uid>,
    question: Question,
    now_ms: i64,
) -> Result<Card, StoreError> {
    let item = question.meta.uid;
    let card = question_to_card(question);
    insert_conversion(
        conn,
        &Conversion {
            folder,
            item,
            from: FitFormat::Question,
            to: FitFormat::Card,
            run,
            now_ms,
        },
    )?;
    Ok(card)
}

/// Log a conversion made on the item during `run` (STORY-0329), from the run screen. The deck is read from the
/// index. Returns `false` and logs nothing when the index does not hold the item.
pub fn log_presented(
    conn: &Connection,
    item: Uid,
    run: Option<Uid>,
    from: FitFormat,
    to: FitFormat,
    now_ms: i64,
) -> Result<bool, StoreError> {
    let Some(folder) = item_folder(conn, item)? else {
        return Ok(false);
    };
    insert_conversion(
        conn,
        &Conversion {
            folder: &folder,
            item,
            from,
            to,
            run,
            now_ms,
        },
    )?;
    Ok(true)
}
