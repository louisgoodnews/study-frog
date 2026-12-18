use super::*;

/// The heading for what a rule measures.
pub fn category(metric: Metric) -> &'static str {
    match metric {
        Metric::StreakDays => "Streaks",
        Metric::RunsFinished => "Runs",
        Metric::ItemsRated | Metric::EasyRatings => "Ratings",
        Metric::ItemsLearned => "Cards",
        Metric::ItemsMastered => "Mastery",
    }
}

/// The order in which the achievement categories are listed.
pub(in super::super) const CATEGORY_ORDER: [&str; 5] = ["Streaks", "Runs", "Ratings", "Cards", "Mastery"];

/// The entries under their headings: the vault's categories first, then one group per stack. The
/// unlocked ones come first within a group.
pub fn groups<'a>(entries: &[&'a Entry]) -> Vec<(String, Vec<&'a Entry>)> {
    let mut groups: Vec<(String, Vec<&'a Entry>)> = Vec::new();
    for e in entries {
        let label = match &e.stack {
            Some(title) => title.clone(),
            None => category(e.metric).to_owned(),
        };
        match groups.iter_mut().find(|(l, _)| *l == label) {
            Some((_, list)) => list.push(e),
            None => groups.push((label, vec![e])),
        }
    }
    let rank = |label: &str| CATEGORY_ORDER.iter().position(|c| *c == label);
    groups.sort_by_key(|(label, _)| rank(label).unwrap_or(CATEGORY_ORDER.len()));
    for (_, list) in &mut groups {
        list.sort_by_key(|e| e.unlocked.is_none());
    }
    groups
}

/// A message announcing what just unlocked, if anything.
pub fn unlock_text(report: &AchievementReport) -> Option<String> {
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
    Some(format!("Achievement unlocked: {}", names.join(", ")))
}

/// Keep the report; announce new unlocks. A failed check is reported but never interrupts anything.
pub fn checked(state: &mut State, result: Result<AchievementReport, String>) -> Vec<Effect> {
    checked_apply(state, result)
}

/// Applies an achievement check to the state: queues an unlock reveal per new entry, shows the unlock text
/// as info, and stores the report. An error becomes an error notice.
pub(in super::super) fn checked_apply(state: &mut State, result: Result<AchievementReport, String>) -> Vec<Effect> {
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
            if let Some(text) = unlock_text(&report) {
                state.notice = Some(Notice {
                    kind: NoticeKind::Info,
                    text,
                });
            }
            state.achievements = Some(report);
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not check achievements: {e}"),
            });
        }
    }
    Vec::new()
}
