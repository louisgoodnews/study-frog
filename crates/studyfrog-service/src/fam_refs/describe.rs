//! Describing an item's references in words: one line per stack that holds it.

use studyfrog_core::civil::{date_from_days, format_date};

use super::types::RefView;

/// One line for each stack that holds the item: its title, whether it is the item's own stack, familiarity,
/// difficulty and due date.
pub fn per_stack(refs: &[RefView]) -> String {
    refs.iter()
        .map(|r| {
            let source = if r.primary { "own" } else { "referenced" };
            let fam = r.percent.map_or("–".to_owned(), |p| format!("{p} %"));
            let diff = r.difficulty.map_or("–".to_owned(), |d| format!("{d:.1}"));
            let due = r.due_ms.map_or("–".to_owned(), |ms| {
                format_date(date_from_days(ms.div_euclid(86_400_000)))
            });
            format!(
                "{} ({source}): familiarity {fam}, difficulty {diff}, due {due}",
                r.title
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
