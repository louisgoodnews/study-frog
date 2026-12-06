//! Global search: a query asks for matches, and an answer for an older query is dropped.
use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_store::overview::ItemRow;
use studyfrog_ui::chrome::ChromeMsg;
use studyfrog_ui::effect::{Effect, EffectBrowse};
use studyfrog_ui::model::Model;

use super::chrome;
use crate::common::views::open_model;

fn row(n: u128, title: &str) -> ItemRow {
    ItemRow {
        uid: Uid(n),
        title: title.into(),
        kind: ItemKind::Card,
        path: format!("{n}.md"),
        due: None,
        status: studyfrog_core::status::Status::New,
    }
}

#[test]
fn searching_asks_for_matches_and_ignores_stale_answers() {
    let mut m = open_model();
    assert_eq!(
        chrome(&mut m, ChromeMsg::SearchEdited(" bon ".into())),
        [
            Effect::Browse(EffectBrowse::SearchItems("bon".into())),
            Effect::Pdf(studyfrog_ui::pdf_types::PdfEffect::Search("bon".into()))
        ]
    );
    chrome(
        &mut m,
        ChromeMsg::SearchResults("bonj".into(), Ok(vec![row(9, "stale")])),
    );
    assert!(
        m.state.chrome.results.is_empty(),
        "an answer for an older query is dropped"
    );
    chrome(
        &mut m,
        ChromeMsg::SearchResults("bon".into(), Ok(vec![row(1, "Bonjour")])),
    );
    assert_eq!(m.state.chrome.results[0].title, "Bonjour");

    assert!(
        chrome(&mut m, ChromeMsg::SearchEdited("   ".into())).is_empty(),
        "nothing to look for"
    );
    assert!(m.state.chrome.results.is_empty(), "and the old results go");
    chrome(&mut m, ChromeMsg::SearchEdited("x".into()));
    chrome(
        &mut m,
        ChromeMsg::SearchResults("x".into(), Err("disk".into())),
    );
    assert!(
        m.state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("Search failed: disk")
    );
    chrome(&mut m, ChromeMsg::SearchClear);
    assert!(m.state.chrome.search.is_empty() && m.state.chrome.results.is_empty());

    let mut none = Model::default();
    assert!(
        chrome(&mut none, ChromeMsg::SearchEdited("x".into())).is_empty(),
        "no vault, no search"
    );
}
