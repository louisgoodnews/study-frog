//! The submissions and grades section of a classroom session's Markdown.

use studyfrog_core::classroom::{AssignmentKind, ClassroomSession, GradeReport, Owner, Submission};

use crate::classroom_markdown::{speaker_name, stamp};

/// Appends the submissions and grades section, one block per submission.
pub(crate) fn push_submissions(lines: &mut Vec<String>, s: &ClassroomSession) {
    lines.push("## Submissions and grades".to_owned());
    lines.push(String::new());
    for sub in &s.submissions {
        lines.push(submission_heading(s, sub));
        lines.push(String::new());
        lines.push(format!("Turned in {}", stamp(sub.submitted_at)));
        lines.push(String::new());
        lines.push(sub.text.clone());
        lines.push(String::new());
        lines.push(grade_line(sub.grade.as_ref()));
        lines.push(String::new());
    }
}

/// The heading of one submission: the assignment title and the owner's label.
fn submission_heading(s: &ClassroomSession, sub: &Submission) -> String {
    let title = s
        .assignments
        .iter()
        .find(|a| a.id == sub.assignment)
        .map_or("unknown assignment", |a| a.title.as_str());
    format!("### {title}: {}", owner_label(s, sub))
}

/// The participant's name, or the group's name within its assignment.
fn owner_label(s: &ClassroomSession, sub: &Submission) -> String {
    match sub.owner {
        Owner::Participant(p) => speaker_name(s, p).to_owned(),
        Owner::Group(g) => s
            .assignments
            .iter()
            .find(|a| a.id == sub.assignment)
            .and_then(|a| match &a.kind {
                AssignmentKind::Group { groups } => groups.get(g),
                AssignmentKind::Solo { .. } => None,
            })
            .map_or_else(|| "unknown group".to_owned(), |g| g.name.clone()),
    }
}

/// The grade sentence, or a note that the submission is not graded yet.
fn grade_line(grade: Option<&GradeReport>) -> String {
    match grade {
        None => "Not graded yet.".to_owned(),
        Some(g) if g.feedback.trim().is_empty() => format!("Grade: {}/{}", g.points, g.max),
        Some(g) => format!("Grade: {}/{}. {}", g.points, g.max, g.feedback),
    }
}
