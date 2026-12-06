//! Shared fixture for the query evaluation tests: a small set of rows and a helper that runs a query.

use studyfrog_core::civil::{date_to_days, parse_date};
use studyfrog_core::event::Difficulty;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::priority::Priority;
use studyfrog_core::query_eval::{Row, run};
use studyfrog_core::query_parse::parse_query;
use studyfrog_core::status::Status;

fn day(text: &str) -> i64 {
    date_to_days(parse_date(text).unwrap())
}

const TODAY: &str = "2026-11-10";

fn row(path: &str, title: &str) -> Row {
    Row {
        path: path.into(),
        title: title.into(),
        body: String::new(),
        kind: ItemKind::Card,
        status: Status::New,
        stacks: vec!["french".into(), "French".into()],
        subjects: Vec::new(),
        teachers: Vec::new(),
        also_in: Vec::new(),
        tags: Vec::new(),
        priority: Priority::Medium,
        difficulty: None,
        familiarity: None,
        due_day: None,
        reviews: 0,
        created_day: Some(day("2026-01-01")),
        updated_day: Some(day("2026-11-01")),
        key: None,
    }
}

fn rows() -> Vec<Row> {
    let mut a = row("french/a.md", "Bonjour");
    (a.status, a.familiarity, a.due_day, a.reviews) =
        (Status::Learning, Some(0.3), Some(day("2026-11-12")), 4);
    a.tags = vec!["exam".into(), "Greeting".into()];
    a.body = "Hello, good morning".into();
    let mut b = row("french/verbs/b.md", "Être");
    (b.status, b.familiarity, b.due_day, b.reviews) =
        (Status::Reviewing, Some(0.9), Some(day("2026-12-24")), 11);
    b.stacks = vec![
        "french".into(),
        "French".into(),
        "french/verbs".into(),
        "Verbs".into(),
    ];
    (b.subjects, b.teachers, b.difficulty) = (
        vec!["Languages".into()],
        vec!["Prof. Dr. Künkelmann, Harry".into()],
        Some(Difficulty::Difficult),
    );
    let mut c = row("maths/c.md", "Prime numbers");
    (c.kind, c.status, c.priority) = (ItemKind::Note, Status::Done, Priority::High);
    c.stacks = vec!["maths".into(), "Mathematics".into()];
    c.subjects = vec!["Maths".into()];
    c.body = "A prime has two divisors.".into();
    let mut d = row("maths/d.md", "Derivatives");
    (d.kind, d.priority, d.difficulty) = (
        ItemKind::Question,
        Priority::Highest,
        Some(Difficulty::Easy),
    );
    d.stacks = vec!["maths".into(), "Mathematics".into()];
    d.updated_day = None;
    d.tags = vec!["Exam".into()];
    vec![a, b, c, d]
}

pub fn found(q: &str) -> Vec<String> {
    let all = rows();
    run(&parse_query(q).unwrap(), &all, day(TODAY))
        .into_iter()
        .map(|i| all[i].title.clone())
        .collect()
}
