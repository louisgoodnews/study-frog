//! The tabs of a stack page and the one remembered for each stack. Pure.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use studyfrog_core::settings::{AppSettings, MAX_STACK_TABS};

use crate::view::help::tr;

/// A tab of the stack page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackTab {
    /// Counts, charts, activity and sub-stacks.
    Summary,
    /// The items of the stack as a table, with its due date and PDFs.
    List,
    /// What is coming up and what is not planned yet.
    Backlog,
    /// The stacks inside this one as a tree.
    Substacks,
    /// The items and stacks on a time axis.
    Roadmap,
    /// The items in a column for each status.
    Board,
    /// The stack's sessions and planned reviews.
    Calendar,
    /// The stack's familiarity report.
    Reports,
    /// What the user wants to reach with the stack.
    Goals,
}

/// The tabs in the order shown, with their stored key and Fluent label key.
pub const TABS: [(StackTab, &str, &str); 9] = [
    (StackTab::Summary, "summary", "wizard-step-summary"),
    (StackTab::List, "list", "folders-view-list"),
    (StackTab::Backlog, "backlog", "ui-items-tab-backlog"),
    (StackTab::Roadmap, "roadmap", "ui-items-tab-roadmap"),
    (StackTab::Board, "board", "shell-burger-board-title"),
    (
        StackTab::Calendar,
        "calendar",
        "shell-burger-calendar-title",
    ),
    (StackTab::Reports, "reports", "shell-burger-reports-title"),
    (
        StackTab::Substacks,
        "substacks",
        "ui-items-summary-substacks",
    ),
    (StackTab::Goals, "goals", "ui-items-goals-editor-label"),
];

/// Interns a dynamically translated label into a bounded static cache (capped at 256 entries).
fn intern_static(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}

/// The name of a tab.
pub fn tab_label(t: StackTab) -> &'static str {
    let key = TABS
        .iter()
        .find(|(x, _, _)| *x == t)
        .map_or("", |(_, _, k)| k);
    if key.is_empty() {
        ""
    } else {
        intern_static(tr(key))
    }
}

/// The tab remembered for the stack at `folder`, else Summary.
pub fn tab_of(app: &AppSettings, folder: &str) -> StackTab {
    let key = app
        .stack_tabs
        .iter()
        .filter_map(|e| e.rsplit_once(':'))
        .find(|(f, _)| *f == folder)
        .map(|(_, k)| k);
    TABS.iter()
        .find(|(_, k, _)| Some(*k) == key)
        .map_or(StackTab::Summary, |(t, _, _)| *t)
}

/// Returns the app settings with the tab chosen for a folder recorded, replacing its earlier entry and keeping only the latest stack tabs.
pub(crate) fn remembered(app: &AppSettings, folder: &str, tab: StackTab) -> AppSettings {
    let key = TABS
        .iter()
        .find(|(t, _, _)| *t == tab)
        .map_or("summary", |(_, k, _)| *k);
    let mut tabs: Vec<String> = app
        .stack_tabs
        .iter()
        .filter(|e| e.rsplit_once(':').is_none_or(|(f, _)| f != folder))
        .cloned()
        .collect();
    tabs.push(format!("{folder}:{key}"));
    let skip = tabs.len().saturating_sub(MAX_STACK_TABS);
    AppSettings {
        stack_tabs: tabs.split_off(skip),
        ..app.clone()
    }
}
