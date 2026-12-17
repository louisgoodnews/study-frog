use super::*;

#[test]
pub(super) fn saved_filters_are_saved_listed_reopened_and_removed() {
    let (vault, mut model, mut worker) = opened("filters");
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    assert!(model.state.library.filters.is_empty());

    send(
        &mut model,
        &mut worker,
        Msg::Library(LibraryMsg::Search(SearchMsg::Mode(true))),
    );
    send(
        &mut model,
        &mut worker,
        Msg::Library(LibraryMsg::Search(SearchMsg::Query("type = card".into()))),
    );
    send(&mut model, &mut worker, bulk(BulkMsg::SaveFilter));
    assert!(
        model.state.notice.as_ref().unwrap().text.contains("name"),
        "a name is needed"
    );
    send(
        &mut model,
        &mut worker,
        bulk(BulkMsg::FilterName("Cards".into())),
    );
    send(&mut model, &mut worker, bulk(BulkMsg::SaveFilter));
    assert_eq!(model.state.library.filters.len(), 1);
    assert!(model.state.library.filter_name.is_empty());
    assert!(
        std::fs::read_to_string(vault.path.join("filters.toml"))
            .unwrap()
            .contains("type = card")
    );

    send(
        &mut model,
        &mut worker,
        Msg::Library(LibraryMsg::Search(SearchMsg::Query("".into()))),
    );
    let everything = titles(&model).len();
    send(
        &mut model,
        &mut worker,
        bulk(BulkMsg::OpenFilter("Cards".into())),
    );
    assert_eq!(model.state.library.search.mode, SearchMode::Query);
    assert_eq!(model.state.library.search.query, "type = card");
    assert!(titles(&model).len() < everything);

    send(
        &mut model,
        &mut worker,
        bulk(BulkMsg::DeleteFilter("Cards".into())),
    );
    assert!(model.state.library.filters.is_empty());
}
