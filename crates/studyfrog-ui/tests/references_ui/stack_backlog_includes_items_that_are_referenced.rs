use super::*;

#[test]
pub(super) fn stack_backlog_includes_items_that_are_referenced() {
    use common::views::lib_item;
    use studyfrog_service::fam_refs::RefView;
    use studyfrog_ui::library_ui::LibraryState;
    use studyfrog_ui::stack_backlog::backlog;

    let mut item = lib_item(10, "Chat");
    item.row.due_day = Some(20_000);
    item.references = vec![
        RefView {
            stack: Uid(1),
            folder: Some("french".into()),
            title: "French".into(),
            primary: true,
            value: None,
            percent: None,
            difficulty: None,
            stability: None,
            due_ms: None,
            reviews: 0,
        },
        RefView {
            stack: Uid(2),
            folder: Some("german".into()),
            title: "German".into(),
            primary: false,
            value: None,
            percent: None,
            difficulty: None,
            stability: None,
            due_ms: None,
            reviews: 0,
        },
    ];
    let lib = LibraryState {
        items: vec![item],
        shown: vec![0],
        ..Default::default()
    };
    let b = backlog(&lib, "german", 20_000);
    assert_eq!(b.up_next, vec![0]);
}

#[test]
pub(super) fn the_library_bulk_bar_supports_add_to_stack() {
    let mut m = open_model();
    m.state.library.selected.insert(Uid(10));
    let fx = apply(
        &mut m,
        Msg::Library(LibraryMsg::Bulk(BulkMsg::Apply(BulkEdit::AddTo(
            "german".into(),
        )))),
    );
    assert_eq!(
        fx,
        [Effect::Library(LibraryEffect::Bulk(
            vec![Uid(10)],
            BulkEdit::AddTo("german".into()),
        ))]
    );
}
