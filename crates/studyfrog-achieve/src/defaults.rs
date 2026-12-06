//! The achievements that exist when the vault has no `achievements.toml`. The ids are stable: an
//! unlock is remembered by its rule id, so an id never changes and a tier is only ever added.

mod catalog;

use studyfrog_core::achievement::AchievementScope::{self, Stack};
use studyfrog_core::achievement::{Metric, Rule};

use catalog::{CATALOG, Row};

/// What a rule asks for, in a sentence.
fn describe(scope: AchievementScope, metric: Metric, n: u32) -> String {
    let of = if scope == Stack { " of a stack" } else { "" };
    match metric {
        Metric::RunsFinished if n == 1 => "Finish a rehearsal run.".to_owned(),
        Metric::RunsFinished => format!("Finish {n} rehearsal runs."),
        Metric::StreakDays => format!("Review something on {n} days in a row."),
        Metric::ItemsRated if scope == Stack => format!("Rate {n} items in a stack."),
        Metric::ItemsRated => format!("Rate {n} items."),
        Metric::EasyRatings => format!("Rate {n} items Easy."),
        Metric::ItemsLearned => format!("Review {n} different items{of}."),
        Metric::ItemsMastered => {
            format!("Have {n} items{of} scheduled 21 days or more ahead.")
        }
    }
}

/// The rule that one catalog row describes.
fn rule((id, title, scope, metric, threshold): &Row) -> Rule {
    Rule {
        id: (*id).to_owned(),
        title: (*title).to_owned(),
        description: describe(*scope, *metric, *threshold),
        scope: *scope,
        metric: *metric,
        threshold: *threshold,
    }
}

/// The built-in set.
pub fn default_rules() -> Vec<Rule> {
    CATALOG.iter().map(rule).collect()
}
