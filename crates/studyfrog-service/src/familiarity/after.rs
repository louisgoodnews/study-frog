//! The familiarity an item has after a rating: its reviews, hints, views and exam folded into one value and a review
//! count.

use rusqlite::Connection;
use studyfrog_core::event::{Difficulty, difficulty_from_name};
use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_report::familiarity::{FamContext, FamEvent, fam_params_default, familiarity};
use studyfrog_store::error::{StoreError, sql_err};
use studyfrog_store::reviews_hinted::load_hinted_in;
use studyfrog_store::schedule::load_reviews_timed_in;
use studyfrog_store::settings::ItemHome;
use studyfrog_store::views::load_views;

use super::exam::exam_date;
use crate::rehearse::RatingTiming;

/// The difficulty the item carries in the index as a mark, or none when it has none.
fn difficulty_mark(conn: &Connection, item: Uid) -> Result<Option<Difficulty>, StoreError> {
    let found: Result<Option<String>, _> = conn.query_row(
        "SELECT difficulty FROM item WHERE uid = ?1",
        [format_ulid(item)],
        |r| r.get(0),
    );
    match found {
        Ok(word) => Ok(word.as_deref().and_then(difficulty_from_name)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(sql_err(e)),
    }
}

/// The item's familiarity after the rating just given, and how many reviews it now has. The answer time of each
/// rating, the hint of each hinted rating (`hinted` is the one just given), the reading time of each view and the
/// exam or due date of the stack all count.
pub(super) fn familiarity_after(
    conn: &Connection,
    home: Option<&ItemHome>,
    (item, rating, timing, hinted, now): (Uid, Rating, Option<RatingTiming>, bool, UnixMs),
) -> Result<Option<(f32, u32)>, StoreError> {
    let stack = home.map_or(Uid(0), |h| h.stack);
    let past = |(r, t): (studyfrog_core::review::Review, Option<(u32, u32)>)| FamEvent::Rating {
        at: r.at,
        rating: r.rating,
        answer_ms: t.map(|t| t.0),
        expected_ms: t.map(|t| t.1),
    };
    let mut events: Vec<FamEvent> = load_reviews_timed_in(conn, (item, stack))?
        .into_iter()
        .map(past)
        .collect();
    events.extend(
        load_hinted_in(conn, (item, stack))?
            .into_iter()
            .map(|at| FamEvent::Hint { at }),
    );
    events.push(FamEvent::Rating {
        at: now,
        rating,
        answer_ms: timing.map(|t| t.answer_ms),
        expected_ms: timing.map(|t| t.expected_ms),
    });
    if hinted {
        events.push(FamEvent::Hint { at: now });
    }
    let reviews = events
        .iter()
        .filter(|e| matches!(e, FamEvent::Rating { .. }))
        .count() as u32;
    events.extend(load_views(conn, item)?.into_iter().map(|v| FamEvent::View {
        at: v.at,
        active_ms: v.active_ms,
        expected_ms: v.expected_ms,
    }));
    let exam = exam_date(conn, home, now)?;
    let ctx = FamContext {
        mark: difficulty_mark(conn, item)?,
        exam,
        ..FamContext::default()
    };
    Ok(familiarity(&events, now, &ctx, &fam_params_default()).map(|f| (f.value, reviews)))
}
