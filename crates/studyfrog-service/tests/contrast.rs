#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The contrastive drill's items and the distinction kept as hints (STORY-0111).

mod contrast_common;
mod recall_common;

use contrast_common::*;
use recall_common::*;

use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::bulk_undo;
use studyfrog_service::compare::score_item_answer;
use studyfrog_service::contrast::{ContrastTarget, answer_core, load_contrast, save_contrast};
use studyfrog_slm::lexical::Lexical;
use studyfrog_slm::score::Verdict;

#[test]
fn the_items_load_in_order_and_the_size_is_checked() {
    let dir = bonds("contrast-load");
    let s = open(&dir);
    let items = load_contrast(&s, &[Uid(11), Uid(10)]).unwrap();
    let titles: Vec<&str> = items.iter().map(|i| i.title.as_str()).collect();
    assert_eq!(titles, ["Covalent bond", "Ionic bond"]);
    assert_eq!(items[0].answer, "electrons are shared");
    assert!(load_contrast(&s, &[Uid(10)]).is_err());
    assert!(load_contrast(&s, &[Uid(10); 5]).is_err());
}

#[test]
fn a_hint_goes_on_each_item_links_the_others_and_is_replaced_later() {
    let dir = bonds("contrast-hints");
    let mut s = open(&dir);
    let uids = [Uid(10), Uid(11), Uid(12)];
    save_contrast(
        &mut s,
        &uids,
        "who\nowns the electrons",
        ContrastTarget::Hints,
        ids(1_700_000_000_000),
    )
    .unwrap();
    let ionic = read(&dir, "bio/ionic.md");
    assert!(
        ionic.contains("electrons are transferred\n\n> Distinction (vs [[Covalent bond]], [[Metallic bond]]): who owns the electrons"),
        "{ionic}"
    );
    let done = save_contrast(
        &mut s,
        &uids,
        "sharing or giving",
        ContrastTarget::Hints,
        ids(1_700_000_000_100),
    )
    .unwrap();
    let ionic = read(&dir, "bio/ionic.md");
    assert_eq!(
        ionic.matches("> Distinction").count(),
        1,
        "replaced: {ionic}"
    );
    assert!(ionic.contains("sharing or giving"));
    let scored = score_item_answer(&s, &Lexical, Uid(10), "electrons are transferred").unwrap();
    assert_eq!(
        scored.score.verdict,
        Verdict::Correct,
        "the hint is not part of the answer"
    );
    assert_eq!(answer_core("x\n\n> Distinction (vs [[Y]]): z"), "x");
    bulk_undo(&mut s, &done.undo).unwrap();
    assert!(
        read(&dir, "bio/ionic.md").contains("who owns the electrons"),
        "undo goes back one save"
    );
}
