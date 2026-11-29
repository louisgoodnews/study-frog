//! Creates or syncs `priority-list.md` from `docs/issues/` front-matter.
//!
//! Preserves curated sections and ordering when `priority-list.md` exists,
//! syncing `- [ ]`/`- [x]` checkboxes to issue `status:` and appending any
//! unlisted non-done epics and standalone stories.

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use crate::issues::Issue;

const DEFAULT_HEADER: &str = "# Priority list\n\n\
Curated priority order, synced with `docs/issues/` by `scripts/priority-list.sh`.\n";

/// Create a fresh `priority-list.md` grouped by status when none exists.
pub fn create(issues: &[Issue]) -> String {
    let mut out = String::from(DEFAULT_HEADER);
    let statuses = [
        ("in_progress", "In progress"),
        ("ready", "Ready"),
        ("blocked", "Blocked"),
        ("review", "Review"),
        ("backlog", "Backlog"),
    ];
    for (status, heading) in statuses {
        let mut epics: Vec<&Issue> = issues
            .iter()
            .filter(|i| i.front.kind == "epic" && i.front.status == status)
            .collect();
        epics.sort_by(|a, b| a.front.id.cmp(&b.front.id));
        if epics.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n## {heading}");
        for epic in epics {
            write_epic_block(&mut out, epic, issues);
        }
    }
    out
}

/// Sync an existing `priority-list.md` against `issues`.
pub fn sync(current: &str, issues: &[Issue]) -> String {
    if current.trim().is_empty() {
        return create(issues);
    }
    let by_id: HashMap<&str, &Issue> = issues.iter().map(|i| (i.front.id.as_str(), i)).collect();
    let mut referenced: HashSet<String> = HashSet::new();
    let mut lines: Vec<String> = Vec::new();

    for raw in current.lines() {
        collect_ids(raw, &by_id, &mut referenced);
        lines.push(sync_line(raw, &by_id));
    }

    let mut out = lines.join("\n");
    if current.ends_with('\n') || !out.ends_with('\n') {
        out.push('\n');
    }
    append_unlisted(&mut out, issues, &referenced);
    out
}

fn sync_line(line: &str, by_id: &HashMap<&str, &Issue>) -> String {
    let trimmed = line.trim_start();
    let indent_len = line.len() - trimmed.len();
    let indent = &line[..indent_len];
    let rest = if let Some(r) = trimmed.strip_prefix("- [ ] ") {
        r
    } else if let Some(r) = trimmed.strip_prefix("- [x] ") {
        r
    } else {
        return line.to_owned();
    };
    let Some(id) = first_linked_id(rest) else {
        return line.to_owned();
    };
    let Some(issue) = by_id.get(id) else {
        return line.to_owned();
    };
    let mark = if issue.front.status == "done" {
        "x"
    } else {
        " "
    };
    format!("{indent}- [{mark}] {rest}")
}

fn first_linked_id(text: &str) -> Option<&str> {
    let open = text.find('[')?;
    let after = &text[open + 1..];
    let close = after.find(']')?;
    let id = &after[..close];
    after[close + 1..]
        .starts_with("(docs/issues/")
        .then_some(id)
}

fn collect_ids(line: &str, by_id: &HashMap<&str, &Issue>, out: &mut HashSet<String>) {
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            break;
        };
        let candidate = &after[..close];
        if by_id.contains_key(candidate) {
            out.insert(candidate.to_owned());
        }
        rest = &after[close + 1..];
    }
}

fn append_unlisted(out: &mut String, issues: &[Issue], referenced: &HashSet<String>) {
    let mut new_epics: Vec<&Issue> = issues
        .iter()
        .filter(|i| {
            i.front.kind == "epic"
                && i.front.status != "done"
                && !referenced.contains(i.front.id.as_str())
        })
        .collect();
    new_epics.sort_by(|a, b| a.front.id.cmp(&b.front.id));

    if new_epics.is_empty() {
        return;
    }
    if !out.contains("\n## Backlog: Future Epics") {
        let _ = writeln!(out, "\n## Backlog: Future Epics");
    }
    for epic in new_epics {
        write_epic_block(out, epic, issues);
    }
}

fn write_epic_block(out: &mut String, epic: &Issue, issues: &[Issue]) {
    let mark = if epic.front.status == "done" {
        "x"
    } else {
        " "
    };
    let _ = writeln!(
        out,
        "- [{mark}] [{}]({}) {}",
        epic.front.id,
        epic.path.display(),
        epic.front.title
    );
    let mut children: Vec<&Issue> = issues
        .iter()
        .filter(|i| {
            i.front.kind == "story"
                && (i.front.epic.as_deref() == Some(epic.front.id.as_str())
                    || i.front.parents.iter().any(|p| p == &epic.front.id))
        })
        .collect();
    children.sort_by(|a, b| a.front.id.cmp(&b.front.id));
    for child in children {
        let cmark = if child.front.status == "done" {
            "x"
        } else {
            " "
        };
        let _ = writeln!(
            out,
            "  - [{cmark}] [{}]({}) {}",
            child.front.id,
            child.path.display(),
            child.front.title
        );
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::issues::Front;

    fn make_issue(id: &str, kind: &str, status: &str, epic: Option<&str>) -> Issue {
        let dir = if kind == "story" {
            "stories".to_owned()
        } else {
            format!("{kind}s")
        };
        Issue {
            path: PathBuf::from(format!("docs/issues/{dir}/{id}.md")),
            dir,
            front: Front {
                id: id.to_owned(),
                kind: kind.to_owned(),
                title: format!("Title {id}"),
                status: status.to_owned(),
                epic: epic.map(str::to_owned),
                parents: Vec::new(),
                estimate: None,
                labels: Vec::new(),
                acceptance_criteria: Vec::new(),
            },
            body: String::new(),
        }
    }

    #[test]
    fn sync_updates_checkboxes_and_appends_unlisted_epics() {
        let issues = vec![
            make_issue("EPIC-001", "epic", "done", None),
            make_issue("EPIC-002", "epic", "backlog", None),
            make_issue("STORY-002", "story", "review", Some("EPIC-002")),
        ];
        let input = "# Priority list\n\n## Backlog: Future Epics\n- [ ] [EPIC-001](docs/issues/epics/EPIC-001.md) Title EPIC-001\n";
        let got = sync(input, &issues);
        assert!(got.contains("- [x] [EPIC-001](docs/issues/epics/EPIC-001.md) Title EPIC-001"));
        assert!(got.contains("- [ ] [EPIC-002](docs/issues/epics/EPIC-002.md) Title EPIC-002"));
        assert!(
            got.contains("  - [ ] [STORY-002](docs/issues/stories/STORY-002.md) Title STORY-002")
        );
    }

    #[test]
    fn create_generates_grouped_priority_list() {
        let issues = vec![
            make_issue("EPIC-010", "epic", "in_progress", None),
            make_issue("STORY-010", "story", "done", Some("EPIC-010")),
        ];
        let got = create(&issues);
        assert!(got.contains("## In progress"));
        assert!(got.contains("- [ ] [EPIC-010]"));
        assert!(got.contains("  - [x] [STORY-010]"));
    }
}
