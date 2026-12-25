//! How a proposed change is shown for review: a headline and the text it would write.

use studyfrog_agent::wiki::{Change, DiaryChange};

use crate::view::help::{tr, tr_args};

/// The headline and the text of a change.
pub fn describe(c: &Change) -> (String, String) {
    match c {
        Change::CreateNote { stack, title, body } => (
            tr_args(
                "ui-agent-change-create-note",
                &[("title", title), ("stack", stack)],
            ),
            body.clone(),
        ),
        Change::CreateCard {
            stack, front, back, ..
        } => (
            tr_args(
                "ui-agent-change-create-card",
                &[("stack", stack), ("front", front)],
            ),
            format!(
                "{}\n{}",
                tr_args("ui-agent-change-front", &[("front", front)]),
                tr_args("ui-agent-change-back", &[("back", back)]),
            ),
        ),
        Change::CreateQuestion {
            stack,
            prompt,
            reference,
            ..
        } => (
            tr_args(
                "ui-agent-change-create-question",
                &[("stack", stack), ("prompt", prompt)],
            ),
            format!(
                "{}\n{}",
                tr_args("ui-agent-change-prompt", &[("prompt", prompt)]),
                tr_args("ui-agent-change-reference", &[("reference", reference)]),
            ),
        ),
        Change::CreatePage { name, text } => (
            tr_args("ui-agent-change-create-page", &[("name", name)]),
            text.clone(),
        ),
        Change::UpdatePage { name, text } => (
            tr_args("ui-agent-change-update-page", &[("name", name)]),
            text.clone(),
        ),
        Change::UpdateItem { uid, fields } => (
            tr_args("ui-agent-change-update-item", &[("uid", &uid.to_string())]),
            fields
                .iter()
                .map(|(k, v)| format!("{k}: {v}"))
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        Change::LogDiary(d) => (
            tr_args("ui-agent-change-log-diary", &[("date", &d.date.to_string())]),
            diary_text(d),
        ),
        Change::PlanSession(p) => {
            let hour = format!("{:02}", p.start_minute / 60);
            let min = format!("{:02}", p.start_minute % 60);
            let dur = p.duration_min.to_string();
            let date = p.date.to_string();
            let none = tr("ui-agent-change-plan-none");
            let stack = p.stack.as_deref().unwrap_or(&none);
            (
                tr_args(
                    "ui-agent-change-plan-session",
                    &[
                        ("title", &p.title),
                        ("date", &date),
                        ("hour", &hour),
                        ("min", &min),
                        ("duration", &dur),
                    ],
                ),
                format!(
                    "{}\n{}\n{}",
                    tr_args("ui-agent-change-plan-kind", &[("kind", &p.kind)]),
                    tr_args("ui-agent-change-plan-stack", &[("stack", stack)]),
                    p.notes,
                ),
            )
        }
    }
}

/// Builds the text describing a diary change: the minutes studied, the ratings and the body.
fn diary_text(d: &DiaryChange) -> String {
    let ratings: Vec<String> = d.ratings.iter().map(|(k, n)| format!("{k}: {n}")).collect();
    let minutes = d.minutes.map_or_else(String::new, |m| {
        format!(
            "{} ",
            tr_args(
                "ui-agent-change-diary-studied",
                &[("minutes", &m.to_string())],
            )
        )
    });
    let ratings_line = tr_args(
        "ui-agent-change-diary-ratings",
        &[("ratings", &ratings.join(", "))],
    );
    format!("{minutes}{ratings_line}\n{}", d.body)
}
