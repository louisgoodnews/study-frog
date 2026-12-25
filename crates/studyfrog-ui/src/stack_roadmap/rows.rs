//! The rows of the roadmap for a stack: its stacks inside it, then its items, each with the bar of its dates.

use studyfrog_core::status::Status;
use studyfrog_store::overview::StackRow;

use crate::library_ui::LibraryState;
use crate::view::help::{tr, tr_args};

use super::layout::{RoadRow, span};

/// The first and last day of an item's bar: from its creation to its due day, never before it starts.
fn item_span(row: &studyfrog_core::query_eval::Row, today: i64) -> (i64, i64) {
    let start = row.created_day.unwrap_or(today);
    (start, row.due_day.unwrap_or(start).max(start))
}

/// The rows for the stack at `folder`: its stacks inside (tree order), then the items directly in it by first date.
pub fn rows(lib: &LibraryState, stacks: &[StackRow], folder: &str, today: i64) -> Vec<RoadRow> {
    let prefix = format!("{folder}/");
    let mut out: Vec<RoadRow> = stacks
        .iter()
        .filter(|s| s.folder.starts_with(&prefix))
        .map(|s| {
            let inside = lib
                .items
                .iter()
                .filter(|i| i.row.stacks.iter().step_by(2).any(|c| *c == s.folder));
            let (start, end) = span(inside.map(|i| item_span(&i.row, today)), today);
            RoadRow {
                title: s.title.clone(),
                depth: s.folder[prefix.len()..].matches('/').count() + 1,
                uid: None,
                folder: Some(s.folder.clone()),
                status: s.status.unwrap_or(Status::New),
                start,
                end,
            }
        })
        .collect();
    let mut items: Vec<RoadRow> = lib
        .items
        .iter()
        .filter(|i| {
            (i.row.stacks.len() >= 2 && i.row.stacks[i.row.stacks.len() - 2] == folder)
                || i.references
                    .iter()
                    .any(|r| r.folder.as_deref() == Some(folder))
        })
        .map(|i| {
            let (start, end) = item_span(&i.row, today);
            let title = if !i.row.stacks.iter().step_by(2).any(|s| s == folder) {
                let inbox = tr("library-table-inbox");
                let from = i
                    .references
                    .iter()
                    .find(|r| r.primary)
                    .map_or(inbox.as_str(), |r| r.title.as_str());
                let suffix = tr_args("library-table-from", &[("from", from)]);
                format!("{} {suffix}", i.row.title)
            } else {
                i.row.title.clone()
            };
            RoadRow {
                title,
                depth: 0,
                uid: Some(i.uid),
                folder: None,
                status: i.row.status,
                start,
                end,
            }
        })
        .collect();
    items.sort_by_key(|r| (r.start, r.uid));
    out.extend(items);
    out
}
