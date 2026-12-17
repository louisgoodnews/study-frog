use super::*;

pub(super) fn item(n: u128, title: &str, prompt: &str, answer: &str) -> ContrastItem {
    ContrastItem {
        uid: Uid(n),
        title: title.into(),
        prompt: prompt.into(),
        answer: answer.into(),
    }
}

pub(super) fn loaded() -> Model {
    let mut m = open_model();
    apply(&mut m, msg(ContrastMsg::Open(vec![Uid(10), Uid(11)])));
    let items = vec![
        item(
            10,
            "Ionic bond",
            "What is an ionic bond?",
            "electrons are transferred",
        ),
        item(
            11,
            "Covalent bond",
            "What is a covalent bond?",
            "electrons are shared",
        ),
    ];
    apply(&mut m, msg(ContrastMsg::Loaded(Ok(items))));
    m
}

#[test]
pub(super) fn a_confused_pair_in_the_reports_opens_the_drill() {
    let mut m = open_model();
    m.state.screen = Screen::Reports;
    m.state.explorer.tab = ReportTab::Leeches;
    let mut b = bundle();
    b.analytics = Box::new(analytics());
    m.state.reports = Some(b);
    let mut h = harness(m);
    h.run_steps(3);
    h.get_by_label("Compare Ionic bond and Covalent bond side by side")
        .click();
    h.run_steps(2);
    let c = h.state().0.state.recall.contrast.clone().expect("open");
    assert_eq!(c.uids, [Uid(10), Uid(11)]);
    assert!(c.busy, "loading");
}

#[test]
pub(super) fn two_to_four_selected_items_offer_the_drill_in_the_library() {
    let mut m = open_model();
    let rows: Vec<_> = (1..=5).map(|i| lib_item(i, &format!("Item {i}"))).collect();
    apply(&mut m, Msg::Library(LibraryMsg::Loaded(Ok(rows))));
    apply(
        &mut m,
        Msg::Library(LibraryMsg::Bulk(BulkMsg::Select(Uid(1), true))),
    );
    let mut h = harness(m);
    h.run_steps(3);
    assert!(
        h.query_by_label("Contrastive drill").is_none(),
        "one item is not enough"
    );
    let mut m = std::mem::take(&mut h.state_mut().0);
    apply(
        &mut m,
        Msg::Library(LibraryMsg::Bulk(BulkMsg::Select(Uid(2), true))),
    );
    let mut h = harness(m);
    h.run_steps(3);
    h.get_by_label("Contrastive drill").click();
    h.run_steps(2);
    assert!(h.state().0.state.recall.contrast.is_some());
    let fx = std::mem::take(&mut h.state_mut().1);
    let load = Effect::Library(LibraryEffect::Recall(RecallEffect::LoadContrast(vec![
        Uid(1),
        Uid(2),
    ])));
    assert!(fx.contains(&load), "{fx:?}");
    let mut m = open_model();
    assert!(apply(&mut m, msg(ContrastMsg::Open(vec![Uid(1)]))).is_empty());
    assert!(m.state.notice.is_some(), "too few items are refused");
}

#[test]
pub(super) fn the_shuffle_never_leaves_an_answer_under_its_own_prompt() {
    for n in 2..=4 {
        for seed in 0..200 {
            let order = shuffled(n, seed);
            let mut sorted = order.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, (0..n).collect::<Vec<_>>());
            assert!(order.iter().enumerate().all(|(k, i)| k != *i), "{order:?}");
        }
    }
}
