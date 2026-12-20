//! The end-of-run format suggestion (STORY-0329 criterion 7, DEC-0079). For each conversion made in a run, the converted
//! items' correct first tries are compared with the run's items that stayed in the original format. Reads only.

use rusqlite::Connection;
use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::familiarity::{FamContext, FamEvent, fam_params_default, familiarity};
use studyfrog_report::format_suggest::{Suggestion, Try, suggest};
use studyfrog_store::error::StoreError;
use studyfrog_store::format_suggest_run::{RunFirstTry, run_first_tries};
use studyfrog_store::reviews_hinted::load_hinted_in;
use studyfrog_store::schedule::load_reviews_timed_in;
use studyfrog_store::settings::item_home;

/// A suggestion for the run: the converted items (now `to`) were faster than the same run's items in `from`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunSuggestion {
    /// The format the converted items were in before.
    pub from: FitFormat,
    /// The format they were converted to, which the suggestion favours.
    pub to: FitFormat,
    /// The medians and sample sizes behind it.
    pub suggestion: Suggestion,
}

/// The suggestion for a run, from the first conversion pair that the evidence supports. `None` when no pair does.
pub fn run_suggestion(conn: &Connection, run: Uid) -> Result<Option<RunSuggestion>, StoreError> {
    let rows = run_first_tries(conn, run)?;
    let mut pairs: Vec<(FitFormat, FitFormat)> = Vec::new();
    for pair in rows.iter().filter_map(|r| r.conversion) {
        if !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }
    let mut familiar = Vec::with_capacity(rows.len());
    for r in &rows {
        familiar.push(familiarity_before(conn, r)?);
    }
    for (from, to) in pairs {
        let tries: Vec<Try> = rows
            .iter()
            .zip(&familiar)
            .filter_map(|(r, fam)| try_for(r, *fam, (from, to)))
            .collect();
        if let Some(suggestion) = suggest(&tries) {
            return Ok(Some(RunSuggestion {
                from,
                to,
                suggestion,
            }));
        }
    }
    Ok(None)
}

/// The try as one side of the pair: converted from `from` to `to`, or never converted and in `from`. Wrong and
/// unmeasured tries, and items converted in another pair, are left out.
fn try_for(
    r: &RunFirstTry,
    familiarity: Option<f64>,
    (from, to): (FitFormat, FitFormat),
) -> Option<Try> {
    if !r.correct {
        return None;
    }
    let latency_ms = f64::from(r.latency_ms?);
    let converted = match r.conversion {
        Some(pair) if pair == (from, to) && r.item_format == to => true,
        None if r.item_format == from => false,
        _ => return None,
    };
    Some(Try {
        converted,
        latency_ms,
        familiarity,
    })
}

/// The item's familiarity just before the try, from its reviews made before it. `None` when it has no history.
fn familiarity_before(conn: &Connection, r: &RunFirstTry) -> Result<Option<f64>, StoreError> {
    let stack = item_home(conn, r.item)?.map_or(Uid(0), |h| h.stack);
    let mut events: Vec<FamEvent> = load_reviews_timed_in(conn, (r.item, stack))?
        .into_iter()
        .filter(|(review, _)| review.at.0 < r.at_ms)
        .map(|(review, timing)| FamEvent::Rating {
            at: review.at,
            rating: review.rating,
            answer_ms: timing.map(|t| t.0),
            expected_ms: timing.map(|t| t.1),
        })
        .collect();
    events.extend(
        load_hinted_in(conn, (r.item, stack))?
            .into_iter()
            .filter(|at| at.0 < r.at_ms)
            .map(|at| FamEvent::Hint { at }),
    );
    let at = UnixMs(r.at_ms);
    Ok(
        familiarity(&events, at, &FamContext::default(), &fam_params_default())
            .map(|f| f64::from(f.value)),
    )
}
