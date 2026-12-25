use super::*;
use crate::model::ui_language::label_args;
use crate::view::help::{tr, tr_args};

/// Returns the catalogue key and display rank for a metric's category.
fn category_meta(metric: Metric) -> (usize, &'static str) {
    match metric {
        Metric::StreakDays => (0, "achievements-cat-streaks"),
        Metric::RunsFinished => (1, "reports-tab-runs"),
        Metric::ItemsRated | Metric::EasyRatings => (2, "achievements-cat-ratings"),
        Metric::ItemsLearned => (3, "ui-items-summary-cards"),
        Metric::ItemsMastered => (4, "achievements-cat-mastery"),
    }
}

/// The heading for what a rule measures.
pub fn category(metric: Metric) -> String {
    tr(category_meta(metric).1)
}

/// The entries under their headings: the vault's categories first, then one group per stack. The
/// unlocked ones come first within a group.
pub fn groups<'a>(entries: &[&'a Entry]) -> Vec<(String, Vec<&'a Entry>)> {
    let mut ranked: Vec<(usize, String, Vec<&'a Entry>)> = Vec::new();
    for e in entries {
        let (rank, label) = match &e.stack {
            Some(title) => (5, title.clone()),
            None => (category_meta(e.metric).0, category(e.metric)),
        };
        match ranked
            .iter_mut()
            .find(|(r, l, _)| *r == rank && *l == label)
        {
            Some((_, _, list)) => list.push(e),
            None => ranked.push((rank, label, vec![e])),
        }
    }
    ranked.sort_by_key(|(rank, _, _)| *rank);
    ranked
        .into_iter()
        .map(|(_, label, mut list)| {
            list.sort_by_key(|e| e.unlocked.is_none());
            (label, list)
        })
        .collect()
}

/// Formats the unlocked names list from a report, if any.
fn unlocked_names(report: &AchievementReport) -> Option<String> {
    if report.new.is_empty() {
        return None;
    }
    let names: Vec<String> = report
        .new
        .iter()
        .map(|e| match &e.stack {
            Some(stack) => format!("{} ({stack})", e.title),
            None => e.title.clone(),
        })
        .collect();
    Some(names.join(", "))
}

/// A message announcing what just unlocked, if anything.
pub fn unlock_text(report: &AchievementReport) -> Option<String> {
    let title = unlocked_names(report)?;
    Some(tr_args("games-companion-unlocked", &[("title", &title)]))
}

/// Keep the report; announce new unlocks. A failed check is reported but never interrupts anything.
pub fn checked(state: &mut State, result: Result<AchievementReport, String>) -> Vec<Effect> {
    checked_apply(state, result)
}

/// Applies an achievement check to the state: queues an unlock reveal per new entry, shows the unlock text
/// as info, and stores the report. An error becomes an error notice.
pub(in super::super) fn checked_apply(
    state: &mut State,
    result: Result<AchievementReport, String>,
) -> Vec<Effect> {
    match result {
        Ok(report) => {
            for entry in &report.new {
                let detail = match &entry.stack {
                    Some(stack) => format!("{} ({stack})", entry.description),
                    None => entry.description.clone(),
                };
                let cosmetic = cosmetic_for_rule(&entry.rule);
                let reveal = UnlockReveal {
                    rule: entry.rule.clone(),
                    title: entry.title.clone(),
                    detail,
                    cosmetic_id: cosmetic.map(|c| c.id),
                    cosmetic_name: cosmetic.map(|c| c.name),
                };
                if state.unlock_queue.active.is_none() {
                    state.unlock_queue.active = Some(reveal);
                } else {
                    state.unlock_queue.pending.push(reveal);
                }
            }
            if let Some(title) = unlocked_names(&report) {
                state.notice = Some(Notice {
                    kind: NoticeKind::Info,
                    text: label_args(
                        &state.lang,
                        "games-companion-unlocked",
                        &[("title", &title)],
                    ),
                });
            }
            state.achievements = Some(report);
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "achievements-check-failed", &[("error", &e)]),
            });
        }
    }
    Vec::new()
}
