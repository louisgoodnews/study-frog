//! Counting the Obsidian syntax in a note body that StudyFrog does not render.

use std::collections::BTreeMap;

/// How many times each unsupported construct (callout, Dataview block, comment, highlight, block reference, math
/// block) appears in `body`. Constructs with no occurrence are left out.
pub(crate) fn count_unsupported(body: &str) -> BTreeMap<&'static str, usize> {
    let mut n = BTreeMap::new();
    let mut add = |k: &'static str, c: usize| {
        if c > 0 {
            *n.entry(k).or_insert(0) += c;
        }
    };
    add(
        "callouts",
        body.lines()
            .filter(|l| l.trim_start().starts_with("> [!"))
            .count(),
    );
    add("dataview blocks", body.matches("```dataview").count());
    add("comments", body.matches("%%").count() / 2);
    add("highlights", body.matches("==").count() / 2);
    add(
        "block references",
        body.lines()
            .filter(|l| {
                l.trim_end().rsplit_once(" ^").is_some_and(|(_, id)| {
                    !id.is_empty() && id.chars().all(|c| c.is_alphanumeric() || c == '-')
                })
            })
            .count(),
    );
    add("math blocks", body.matches("$$").count() / 2);
    n
}
