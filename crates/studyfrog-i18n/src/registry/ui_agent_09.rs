//! Part 09 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 09).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-staged-proposals",
        "Proposals from AI tools",
        "ui-agent",
    ),
    entry(
        "ui-agent-staged-proposals-intro",
        "AI tools connected over MCP proposed these. Nothing is written until you review and apply a proposal.",
        "ui-agent",
    ),
    entry("ui-agent-staged-changes", "{ $count } changes", "ui-agent"),
    entry(
        "ui-agent-staged-review",
        "Review \"{ $summary }\"",
        "ui-agent",
    ),
    entry(
        "ui-agent-staged-review-hint",
        "Reviews this proposed change: approve it or leave it out.",
        "ui-agent",
    ),
    entry(
        "ui-agent-staged-discard",
        "Discard \"{ $summary }\"",
        "ui-agent",
    ),
    entry(
        "ui-agent-staged-discard-hint",
        "Throws away this.",
        "ui-agent",
    ),
    entry(
        "ui-agent-staged-changes-heading",
        "Changes by AI tools",
        "ui-agent",
    ),
    entry("ui-agent-staged-undo", "Undo: { $label }", "ui-agent"),
    entry(
        "ui-agent-staged-undo-hint",
        "Undoes this change.",
        "ui-agent",
    ),
    entry("ui-agent-wiki-proposal", "Proposal", "ui-agent"),
    entry(
        "ui-agent-wiki-accept",
        "Accept change { $n }: { $title }",
        "ui-agent",
    ),
    entry("ui-agent-wiki-apply", "Apply accepted changes", "ui-agent"),
    entry(
        "ui-agent-wiki-apply-hint",
        "Applies the changes you accepted.",
        "ui-agent",
    ),
    entry("ui-agent-wiki-discard", "Discard proposal", "ui-agent"),
    entry(
        "ui-agent-wiki-discard-hint",
        "Throws away the proposed changes.",
        "ui-agent",
    ),
    entry("ui-agent-wiki-pdf-page", "page { $page }", "ui-agent"),
    entry(
        "ui-agent-wiki-pdf-pages",
        "pages { $first } to { $last }",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-pdf-reading",
        "Also reading { $path }, { $pages }. The cards and questions it proposes keep a link to the page.",
        "ui-agent",
    ),
    entry("ui-agent-wiki-pdf-stop", "Stop reading it", "ui-agent"),
    entry(
        "ui-agent-wiki-pdf-stop-hint",
        "Stops reading the text aloud.",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-help-read",
        "Also read my help pages ({ $count })",
        "ui-agent",
    ),
    entry("ui-agent-wiki-help-open", "Open help", "ui-agent"),
    entry(
        "ui-agent-wiki-help-open-hint",
        "Opens the help page about this.",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-using",
        "Using { $name } ({ $model })",
        "ui-agent",
    ),
];
