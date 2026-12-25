//! Indirect and plural UI registry entries, part 7 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 7.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-pacer-behind",
        "Behind: only { $pct } % of the cards would be at 90 % recall on the day; study more each day or start earlier.",
        "ui-reports",
    ),
    entry("reports-pacer-exam-line", "{ $n ->", "ui-reports"),
    entry("reports-pacer-new-cards", "{ $n ->", "ui-reports"),
    entry("reports-pacer-days", "{ $n ->", "ui-reports"),
    entry(
        "reports-pacer-study-line",
        "Start { $new_cards } a day for { $study_days } ({ $unseen } never seen), then keep the last { $rest_days } for consolidation.",
        "ui-reports",
    ),
    entry("reports-pacer-reviews", "{ $n ->", "ui-reports"),
    entry("reports-pacer-minutes", "{ $n ->", "ui-reports"),
    entry("reports-pacer-cards", "{ $n ->", "ui-reports"),
    entry(
        "reports-pacer-consolidation-reviews",
        "{ $n ->",
        "ui-reports",
    ),
    entry(
        "reports-pacer-workload-line",
        "About { $reviews } and { $minutes } a day; { $volatile_cards } would fall under 90 % without another review, about { $consolidation_reviews } at the end.",
        "ui-reports",
    ),
    entry("reports-cog-bin-plus", "{ $start }+ s", "ui-reports"),
    entry("reports-cog-scatter-zero", "0 s", "ui-reports"),
    entry(
        "reports-cog-scatter-words-top",
        "{ $top } s words",
        "ui-reports",
    ),
    entry(
        "reports-cog-scatter-answer-top",
        "{ $top } s answer",
        "ui-reports",
    ),
    entry(
        "reports-forecast-days-range",
        "Days { $from }-{ $to }",
        "ui-reports",
    ),
    entry("reports-forecast-unit-reviews", "reviews", "ui-reports"),
    entry(
        "reports-forecast-value",
        "{ $value } { $unit }",
        "ui-reports",
    ),
    entry(
        "reports-forecast-detail",
        "new { $new }, learning { $learning }, young { $young }, mature { $mature }; typical { $typical }, { $low } to { $high } { $unit } in a low or busy future",
        "ui-reports",
    ),
    entry("ui-misc-untitled", "(untitled)", "ui-misc"),
    entry(
        "ui-misc-grade-choice-line",
        "Your answer earned { $pct } % ({ $rule }). Suggested rating: { $rating }.",
        "ui-misc",
    ),
];
