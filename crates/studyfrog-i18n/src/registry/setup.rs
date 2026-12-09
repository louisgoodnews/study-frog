//! The `setup` entries of the key registry, part 1 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `setup` area, part 1.
pub const SETUP: &[KeyEntry] = &[
    entry("setup-review-order-due", "due items first", "setup"),
    entry("setup-review-order-sequential", "in order", "setup"),
    entry("setup-review-order-hardest", "hardest first", "setup"),
    entry("setup-review-order-easiest", "easiest first", "setup"),
    entry(
        "setup-review-order-stalest",
        "not seen for longest first",
        "setup",
    ),
    entry(
        "setup-review-order-lowest-retrievability",
        "most likely forgotten first",
        "setup",
    ),
    entry(
        "setup-review-order-least-familiar",
        "least familiar first",
        "setup",
    ),
    entry("setup-review-state-any", "any state", "setup"),
    entry("setup-review-state-new", "new items only", "setup"),
    entry(
        "setup-review-state-learned",
        "already learned items",
        "setup",
    ),
    entry("setup-review-state-due", "items due now", "setup"),
    entry("setup-review-state-not-due", "items not due yet", "setup"),
    entry("setup-review-all-stacks", "all stacks", "setup"),
    entry("setup-review-all-kinds", "all kinds", "setup"),
    entry("setup-review-kinds-count", "{ $count } kind(s)", "setup"),
    entry(
        "setup-review-what-line",
        "{ $stacks }; { $kinds }; { $state }",
        "setup",
    ),
    entry(
        "setup-review-match-round-practice",
        "match round (pairs of your items; practice only)",
        "setup",
    ),
    entry("setup-review-mode-flip", "flip cards", "setup"),
    entry("setup-review-mode-answer", "type answers", "setup"),
    entry(
        "setup-review-mode-exam",
        "exam (written answers, graded; cards and questions only)",
        "setup",
    ),
    entry("setup-review-mode-match", "match round", "setup"),
    entry("setup-review-cloze-only", ", cloze items only", "setup"),
    entry("setup-review-shuffled", ", shuffled", "setup"),
    entry("setup-review-no-limit", "no limit", "setup"),
    entry("setup-review-limit-at-most", "at most { $limit }", "setup"),
    entry(
        "setup-review-how-line",
        "{ $mode }{ $cloze }; { $order }{ $shuffle }; { $limit }",
        "setup",
    ),
];
