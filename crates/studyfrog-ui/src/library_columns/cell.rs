//! What a row of the library list shows in each column, as text.
use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_core::plan::item_kind_name;
use studyfrog_core::priority::priority_name;
use studyfrog_core::query_eval::Row;
use studyfrog_core::status::status_label;

use super::columns::Column;

/// Format a day number as a date, or a dash when there is no day.
fn date_text(day: Option<i64>) -> String {
    day.map_or_else(|| "–".to_owned(), |d| format_date(date_from_days(d)))
}

/// What a row shows in a column.
pub fn cell(row: &Row, c: Column) -> String {
    let list = |v: &[String]| {
        if v.is_empty() {
            "–".to_owned()
        } else {
            v.join(", ")
        }
    };
    match c {
        Column::Title => row.title.clone(),
        Column::Type => item_kind_name(row.kind).to_owned(),
        Column::Status => status_label(row.status).to_owned(),
        Column::Priority => priority_name(row.priority).to_owned(),
        Column::Difficulty => row.difficulty.map_or_else(
            || "–".to_owned(),
            |d| studyfrog_core::event::difficulty_name(d).to_owned(),
        ),
        Column::Familiarity => row
            .familiarity
            .map_or_else(|| "–".to_owned(), |f| format!("{:.0} %", f * 100.0)),
        Column::Stack => row.stacks.last().cloned().unwrap_or_else(|| "–".to_owned()),
        Column::AlsoIn => list(&row.also_in),
        Column::Subjects => list(&row.subjects),
        Column::Tags => list(&row.tags),
        Column::Reviews => row.reviews.to_string(),
        Column::Due => date_text(row.due_day),
        Column::Created => date_text(row.created_day),
        Column::Updated => date_text(row.updated_day),
        Column::Path => row.path.clone(),
        Column::Key => row.key.clone().unwrap_or_else(|| "–".to_owned()),
    }
}
