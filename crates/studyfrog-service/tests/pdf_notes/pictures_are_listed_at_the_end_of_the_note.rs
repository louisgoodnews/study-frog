use super::*;

#[test]
pub(super) fn pictures_are_listed_at_the_end_of_the_note() {
    let (dir, mut s) = session("pics");
    let pictures = vec!["assets/fig-1.png".to_owned()];
    let r = NoteRequest {
        pictures: &pictures,
        ..req(0, 0, None)
    };
    let (_, made) = note_from_pdf(&mut s, &r, ids(9)).unwrap();
    let text = fs::read_to_string(dir.0.join(&made.path)).unwrap();
    assert!(
        text.trim_end().ends_with("![fig-1](assets/fig-1.png)"),
        "{text}"
    );
}

#[test]
pub(super) fn a_card_and_a_question_are_made_with_the_page_as_their_source() {
    use studyfrog_service::create_more::NewKind;
    use studyfrog_service::pdf_notes::{ItemRequest, item_from_pdf};
    let (dir, mut s) = session("items");
    let base = ItemRequest {
        kind: NewKind::Card,
        pdf: "bio/three.pdf",
        page: 2,
        front: "What is third?",
        back: "Gamma",
        folder: "bio",
    };
    let (_, card) = item_from_pdf(&mut s, &base, ids(5)).unwrap();
    let text = fs::read_to_string(dir.0.join(&card.path)).unwrap();
    assert!(
        text.contains("source: \"bio/three.pdf#page=3\"") && text.contains("Gamma"),
        "{text}"
    );
    let q = ItemRequest {
        kind: NewKind::Question,
        front: "Name the second letter",
        back: "Beta",
        page: 1,
        ..base
    };
    item_from_pdf(&mut s, &q, ids(6)).unwrap();
    let from = items_made_from(&s.conn, "bio/three.pdf", None).unwrap();
    let kinds: Vec<&str> = from.iter().map(|i| i.kind.as_str()).collect();
    assert_eq!(kinds.len(), 2);
    assert!(kinds.contains(&"card") && kinds.contains(&"question"));
    assert!(
        item_from_pdf(&mut s, &ItemRequest { back: "", ..base }, ids(7)).is_err(),
        "both sides are needed"
    );
    assert!(item_from_pdf(&mut s, &ItemRequest { page: 9, ..base }, ids(8)).is_err());
    assert!(
        item_from_pdf(
            &mut s,
            &ItemRequest {
                kind: NewKind::Note,
                ..base
            },
            ids(8)
        )
        .is_err()
    );
}
