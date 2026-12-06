#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Cloze property tests: arbitrary text is safe to mask, and gapped cards survive a round trip.

use proptest::prelude::*;
use studyfrog_md::cloze::{cloze_answers, mask_cloze, next_cloze_index, reveal_cloze};
use studyfrog_md::parse::parse_doc;
use studyfrog_md::render::render_doc;

fn answer() -> impl Strategy<Value = String> {
    "[A-Za-z0-9 ,.()-]{1,12}".prop_filter("blank", |s| !s.trim().is_empty())
}

fn gapped() -> impl Strategy<Value = (String, Vec<(u8, String)>)> {
    prop::collection::vec((1_u8..=5, answer(), "[a-z ]{0,8}"), 1..6).prop_map(|parts| {
        let text = parts
            .iter()
            .map(|(n, a, filler)| format!("{filler}{{{{c{n}::{a}}}}}"))
            .collect();
        let gaps = parts.into_iter().map(|(n, a, _)| (n, a)).collect();
        (text, gaps)
    })
}

proptest! {
    #[test]
    fn any_text_is_safe_to_mask_and_reveal(text in "(\\PC|\n){0,120}", active in 1_u8..=99) {
        let _ = mask_cloze(&text, active);
        let _ = reveal_cloze(&text, active);
        let _ = next_cloze_index(&text);
    }

    #[test]
    fn masking_hides_exactly_the_active_answers((text, gaps) in gapped(), pick in 0_usize..6) {
        let active = gaps[pick % gaps.len()].0;
        let masked = mask_cloze(&text, active);
        prop_assert!(!masked.contains("{{c"));
        let hidden = gaps.iter().filter(|(n, _)| *n == active).count();
        prop_assert_eq!(masked.matches("`[...]`").count(), hidden);
        let expected: Vec<String> = gaps
            .iter()
            .filter(|(n, _)| *n == active)
            .map(|(_, a)| a.trim().to_owned())
            .collect();
        prop_assert_eq!(cloze_answers(&text, active), expected);
    }

    #[test]
    fn a_card_and_a_note_with_gaps_survive_the_round_trip((text, _) in gapped()) {
        let card = format!("---\nid: 0000000000000000000000000A\nkind: card\ntitle: T\n---\n{text}\n???\nextra\n");
        let doc = parse_doc(&card).unwrap();
        prop_assert_eq!(parse_doc(&render_doc(&doc).unwrap()).unwrap(), doc.clone());
        let note = format!("---\nid: 0000000000000000000000000B\nkind: note\ntitle: N\n---\n{text}\n");
        let doc = parse_doc(&note).unwrap();
        let again = render_doc(&doc).unwrap();
        prop_assert!(again.contains(&text));
        prop_assert_eq!(parse_doc(&again).unwrap(), doc);
    }
}
