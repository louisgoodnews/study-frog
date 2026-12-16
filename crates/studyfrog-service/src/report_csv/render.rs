//! Renders the whole CSV table and the name of its file.

use super::data::ReportCsvData;
use super::extras::extra_rows;
use super::measures::{latency_rows, retention_rows};
use super::row::row;
use super::runs::run_rows;

/// The table, header first, with `\r\n` between rows as RFC 4180 asks.
pub fn report_csv(d: &ReportCsvData<'_>) -> String {
    let mut rows = vec![
        "section,subject,metric,value".to_owned(),
        row("summary", "all", "reviews", d.reviews),
    ];
    rows.extend(d.extras.map(extra_rows).unwrap_or_default());
    rows.extend(retention_rows(d.retention));
    rows.extend(latency_rows(d.latency));
    for (day, expected) in d.forecast.iter().enumerate() {
        let subject = format!("day {day}");
        rows.push(row(
            "forecast",
            &subject,
            "expected_reviews",
            format!("{expected:.1}"),
        ));
    }
    for (tenth, items) in d.spread.iter().enumerate() {
        let subject = format!("{}-{} %", tenth * 10, tenth * 10 + 9);
        rows.push(row("familiarity", &subject, "items", items));
    }
    rows.push(row("familiarity", "no history", "items", d.unscored));
    rows.extend(run_rows(d.runs));
    rows.join("\r\n") + "\r\n"
}

/// The file name of an export: `studyfrog-report-<vault>-<date>.csv`, with the vault name cleaned.
pub fn report_csv_name(vault: &str, day: &str) -> String {
    let clean: String = vault
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("studyfrog-report-{clean}-{day}.csv")
}
