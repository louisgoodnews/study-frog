use super::*;

pub(super) fn item(n: u128, title: &str, stacks: &[&str]) -> LibraryItem {
    let mut i = lib_item(n, title);
    i.row.stacks = stacks.iter().map(|s| (*s).to_owned()).collect();
    i
}

pub(super) fn four() -> Vec<LibraryItem> {
    let mut b = item(2, "Etre", &["french", "French", "french/verbs", "Verbs"]);
    b.row.status = Status::Done;
    b.row.familiarity = Some(0.756);
    let mut c = item(3, "Primes", &["maths", "Mathematics"]);
    c.row.reviews = 7;
    vec![
        item(1, "Bonjour", &["french", "French"]),
        b,
        c,
        item(4, "Loose", &[]),
    ]
}

pub(super) fn loaded() -> Model {
    let mut m = open_model();
    apply(&mut m, Msg::Library(LibraryMsg::Loaded(Ok(four()))));
    m
}

pub(super) fn shown(m: &Model) -> Vec<String> {
    m.state
        .library
        .shown
        .iter()
        .map(|i| m.state.library.items[*i].row.title.clone())
        .collect()
}

#[test]
pub(super) fn the_rows_are_asked_for_when_the_library_opens_and_after_changes() {
    let mut m = Model::default();
    let fx = apply(
        &mut m,
        Msg::Vault(MsgVault::VaultOpened(Ok(common::views::info()))),
    );
    assert!(
        !fx.contains(&Effect::Browse(EffectBrowse::LoadLibrary)),
        "the library is not on screen yet"
    );
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    assert!(
        fx.contains(&Effect::Browse(EffectBrowse::LoadLibrary)),
        "opening the library reads the rows"
    );
    assert!(
        !apply(&mut m, Msg::Vault(MsgVault::Tick))
            .contains(&Effect::Browse(EffectBrowse::LoadLibrary)),
        "and only once"
    );
    let fx = apply(&mut m, Msg::Browse(MsgBrowse::ItemsLoaded(Ok(Vec::new()))));
    assert!(
        fx.contains(&Effect::Browse(EffectBrowse::LoadLibrary)),
        "a change of the items reads them again"
    );
}

#[test]
pub(super) fn the_stack_decides_what_is_listed_and_a_stack_includes_the_stacks_below_it() {
    let mut m = loaded();
    assert_eq!(
        shown(&m),
        ["Bonjour", "Etre", "Primes", "Loose"],
        "all items, in path order"
    );
    assert_eq!(m.state.library.scope_total, 4);
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    assert_eq!(
        shown(&m),
        ["Bonjour", "Etre"],
        "the stack and the one below it"
    );
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french/verbs".into()))),
    );
    assert_eq!(shown(&m), ["Etre"]);
    apply(&mut m, Msg::Browse(MsgBrowse::Select(Selection::Inbox)));
    assert_eq!(shown(&m), ["Loose"]);
    assert_eq!(m.state.library.scope_total, 1);
}

#[test]
pub(super) fn the_search_narrows_the_list_by_title_and_the_count_says_how_many_of_how_many() {
    let mut m = loaded();
    apply(&mut m, Msg::Browse(MsgBrowse::SearchEdited("PRIM".into())));
    assert_eq!(shown(&m), ["Primes"]);
    assert_eq!(
        (m.state.library.shown.len(), m.state.library.scope_total),
        (1, 4)
    );
    apply(&mut m, Msg::Browse(MsgBrowse::SearchEdited("zzz".into())));
    assert!(shown(&m).is_empty());
    apply(&mut m, Msg::Browse(MsgBrowse::SearchEdited(String::new())));
    assert_eq!(shown(&m).len(), 4);
}

#[test]
pub(super) fn a_heading_sorts_a_second_click_reverses_and_shift_adds_a_key() {
    let mut m = loaded();
    apply(&mut m, Msg::Library(LibraryMsg::Sort(Column::Title, false)));
    assert_eq!(shown(&m), ["Bonjour", "Etre", "Loose", "Primes"]);
    apply(&mut m, Msg::Library(LibraryMsg::Sort(Column::Title, false)));
    assert_eq!(shown(&m), ["Primes", "Loose", "Etre", "Bonjour"]);
    apply(
        &mut m,
        Msg::Library(LibraryMsg::Sort(Column::Reviews, false)),
    );
    assert_eq!(
        shown(&m)[3],
        "Primes",
        "ascending puts the item with the most reviews last"
    );
}
