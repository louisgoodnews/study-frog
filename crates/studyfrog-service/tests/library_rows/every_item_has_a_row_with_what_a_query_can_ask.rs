use super::*;

#[test]
pub(super) fn every_item_has_a_row_with_what_a_query_can_ask() {
    let (_dir, list) = rows("fields");
    assert_eq!(list.len(), 4, "stacks are not items");
    let a = row(&list, "Bonjour");
    assert_eq!(
        (a.status, a.reviews),
        (Status::Learning, 3),
        "derived from the reviews"
    );
    assert!(
        a.familiarity.unwrap() > 0.3,
        "ratings and a view count: {:?}",
        a.familiarity
    );
    assert_eq!(a.stacks, ["french", "French"]);
    assert_eq!(a.subjects, ["Languages, modern"]);
    assert_eq!(a.teachers, ["Prof. Dr. Künkelmann, Harry"]);
    assert_eq!(a.tags, ["exam", "greeting"]);
    assert_eq!(
        format!("{:?}", a.priority),
        "High",
        "inherited from the stack"
    );
    assert!(a.body.contains("Good morning"));
    assert_eq!(a.due_day, Some((NOW + 3 * DAY) / DAY), "the next review");
    let b = row(&list, "Etre");
    assert_eq!(b.status, Status::Done, "a stored status wins");
    assert_eq!(
        b.stacks,
        ["french", "French", "french/verbs", "Verbs"],
        "the stack and every stack above it"
    );
    assert!(
        b.familiarity.is_none() && b.due_day.is_none(),
        "never reviewed"
    );
    let loose = row(&list, "Loose");
    assert!(
        loose.stacks.is_empty() && loose.subjects.is_empty(),
        "an item in the inbox"
    );
}

#[test]
pub(super) fn queries_run_over_the_rows_of_a_real_vault() {
    let (_dir, list) = rows("queries");
    assert_eq!(titles(&list, "stack = french"), ["Bonjour", "Etre"]);
    assert_eq!(titles(&list, "stack = verbs"), ["Etre"]);
    assert_eq!(titles(&list, "status = learning"), ["Bonjour"]);
    assert_eq!(titles(&list, "text ~ baker"), ["Bonjour"]);
    assert_eq!(
        titles(
            &list,
            "teacher = \"Prof. Dr. Künkelmann, Harry\" AND type = card"
        ),
        ["Bonjour", "Etre"]
    );
    assert_eq!(titles(&list, "tag = exam"), ["Bonjour"]);
    assert_eq!(titles(&list, "type = note"), ["Primes"]);
    assert_eq!(
        titles(&list, "familiarity IS EMPTY AND status != done"),
        ["Loose", "Primes"]
    );
    assert_eq!(titles(&list, "difficulty = difficult"), ["Etre"]);
    assert_eq!(
        titles(&list, "ORDER BY title"),
        ["Bonjour", "Etre", "Loose", "Primes"]
    );
    assert_eq!(
        titles(&list, "priority >= high ORDER BY title"),
        ["Bonjour", "Etre"]
    );
}
