//! Summary and stack rows of the CSV report, from the extra numbers of the vault.

use crate::report_extras::ReportExtras;

use super::row::row;

/// The vault totals, and a group of rows for each stack, from the extra numbers.
pub(super) fn extra_rows(x: &ReportExtras) -> Vec<String> {
    let t = &x.totals;
    let mut rows = vec![
        row("summary", "all", "learned", t.learned),
        row("summary", "all", "mastered", t.mastered),
        row("summary", "all", "streak_days", t.streak_days),
    ];
    for s in &x.stacks {
        let subject = format!("{} ({})", s.title, s.folder);
        let counts = [
            ("items", s.items),
            ("due", s.due),
            ("learned", s.learned),
            ("mastered", s.mastered),
            ("reviews", s.reviews),
        ];
        rows.extend(counts.map(|(metric, v)| row("stack", &subject, metric, v)));
        if let Some(days) = s.average_interval_days {
            rows.push(row(
                "stack",
                &subject,
                "average_interval_days",
                format!("{days:.1}"),
            ));
        }
        if s.reviews > 0 {
            let rate = f64::from(s.recalled) / f64::from(s.reviews);
            rows.push(row(
                "stack",
                &subject,
                "retention_rate",
                format!("{rate:.4}"),
            ));
        }
    }
    rows
}
