use super::*;

pub(super) const CARD: &str =
    "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Bonjour\n---\nq\n???\na\n";

pub(super) fn at(m: &mut Model, now: f64) {
    m.state.now = now;
}

pub(super) fn open(m: &mut Model, text: &str, uid: u128) {
    let doc = studyfrog_md::parse::parse_doc(text).unwrap();
    let loaded = LoadedDoc {
        path: "s/a.md".into(),
        doc,
        hash: 1,
    };
    apply(m, Msg::Vault(MsgVault::Navigate(Screen::Editor)));
    apply(
        m,
        Msg::Editor(MsgEditor::DocumentLoaded(Uid(uid), Ok(loaded))),
    );
}

/// Move the clock to `to` in one-second steps, with input at every step.
pub(super) fn work(m: &mut Model, from: u32, to: u32) {
    for t in from..=to {
        at(m, f64::from(t));
        apply(m, Msg::Vault(MsgVault::Activity));
        apply(m, Msg::Vault(MsgVault::Tick));
    }
}

pub(super) fn recorded(fx: &[Effect]) -> Vec<(ViewKind, u32)> {
    fx.iter()
        .filter_map(|e| match e {
            Effect::Rehearsal(EffectRehearsal::RecordView(v)) => Some((v.kind, v.active_ms)),
            _ => None,
        })
        .collect()
}

#[test]
pub(super) fn a_visit_is_recorded_when_the_page_is_left() {
    let mut m = open_model();
    at(&mut m, 100.0);
    open(&mut m, CARD, 0xA);
    assert!(m.state.view.is_some(), "the visit starts with the page");
    work(&mut m, 101, 110);
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    assert_eq!(recorded(&fx), [(ViewKind::View, 10_000)]);
    assert!(m.state.view.is_none());
}

#[test]
pub(super) fn idle_time_is_not_counted_and_the_clock_resumes_with_input() {
    let mut m = open_model();
    at(&mut m, 0.0);
    open(&mut m, CARD, 0xA);
    work(&mut m, 1, 10);
    for t in 11..=200 {
        at(&mut m, f64::from(t));
        apply(&mut m, Msg::Vault(MsgVault::Tick));
    }
    work(&mut m, 201, 205);
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    let [(ViewKind::View, ms)] = recorded(&fx)[..] else {
        panic!("{fx:?}")
    };
    // 10 s of work, then 60 s of grace after the last input, then 5 s of work after the break.
    assert!((70_000..=76_000).contains(&ms), "{ms}");
}

#[test]
pub(super) fn a_long_gap_between_ticks_counts_as_a_few_seconds_at_most() {
    let mut m = open_model();
    at(&mut m, 0.0);
    open(&mut m, CARD, 0xA);
    at(&mut m, 3600.0);
    apply(&mut m, Msg::Vault(MsgVault::Activity));
    apply(&mut m, Msg::Vault(MsgVault::Tick));
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    assert_eq!(
        recorded(&fx),
        [(ViewKind::View, 5_000)],
        "a suspended computer is not time on the page"
    );
}

#[test]
pub(super) fn accidental_opens_are_not_recorded_and_one_second_is_the_least_that_is() {
    let mut short = open_model();
    at(&mut short, 0.0);
    open(&mut short, CARD, 0xA);
    at(&mut short, 0.5);
    apply(&mut short, Msg::Vault(MsgVault::Activity));
    apply(&mut short, Msg::Vault(MsgVault::Tick));
    assert!(
        recorded(&apply(
            &mut short,
            Msg::Vault(MsgVault::Navigate(Screen::Library))
        ))
        .is_empty()
    );

    let mut enough = open_model();
    at(&mut enough, 0.0);
    open(&mut enough, CARD, 0xA);
    work(&mut enough, 1, 1);
    let fx = apply(&mut enough, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    assert_eq!(recorded(&fx), [(ViewKind::View, 1_000)]);
}
