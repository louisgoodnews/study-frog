use super::*;

#[test]
pub(super) fn sorting_by_several_columns_keeps_at_most_three_keys_and_ignores_unsortable_ones() {
    let mut m = loaded();
    for c in [Column::Status, Column::Reviews, Column::Title, Column::Type] {
        apply(&mut m, Msg::Library(LibraryMsg::Sort(c, true)));
    }
    let keys: Vec<Field> = m.state.library.sort.iter().map(|o| o.field).collect();
    assert_eq!(keys.len(), 3, "{keys:?}");
    let before = m.state.library.sort.clone();
    apply(&mut m, Msg::Library(LibraryMsg::Sort(Column::Tags, false)));
    assert_eq!(m.state.library.sort, before, "tags cannot be sorted");
    apply(
        &mut m,
        Msg::Library(LibraryMsg::Sort(Column::Familiarity, false)),
    );
    assert_eq!(
        m.state.library.sort,
        [Order {
            field: Field::Familiarity,
            descending: false
        }]
    );
}

#[test]
pub(super) fn columns_are_shown_or_hidden_in_a_fixed_order_the_title_stays_and_the_choice_is_saved()
{
    let mut m = loaded();
    assert_eq!(m.state.library.columns, DEFAULT_COLUMNS);
    let fx = apply(
        &mut m,
        Msg::Library(LibraryMsg::ToggleColumn(Column::Familiarity)),
    );
    assert!(m.state.library.columns.contains(&Column::Familiarity));
    let [Effect::Vault(EffectVault::SaveAppSettings(app))] = &fx[..] else {
        panic!("{fx:?}")
    };
    assert_eq!(
        app.library_columns.as_deref(),
        Some("title,key,type,status,priority,familiarity,due")
    );
    apply(
        &mut m,
        Msg::Library(LibraryMsg::ToggleColumn(Column::Status)),
    );
    assert!(!m.state.library.columns.contains(&Column::Status));
    assert!(
        apply(
            &mut m,
            Msg::Library(LibraryMsg::ToggleColumn(Column::Title))
        )
        .is_empty(),
        "the title cannot be hidden"
    );
    assert_eq!(m.state.library.columns[0], Column::Title);
}

#[test]
pub(super) fn stored_columns_read_back_ignoring_unknown_words_and_starting_with_the_title() {
    assert_eq!(
        columns_from_text("status,nonsense,due,status"),
        [Column::Title, Column::Status, Column::Due]
    );
    assert_eq!(columns_from_text(""), [Column::Title]);
    for (c, word, _) in COLUMNS {
        assert!(columns_from_text(word).contains(&c), "{word}");
    }
    let all: Vec<Column> = COLUMNS.iter().map(|(c, _, _)| *c).collect();
    assert_eq!(columns_from_text(&columns_to_text(&all)), all);
    let mut m = Model::default();
    let app = studyfrog_core::settings::AppSettings {
        first_run: false,
        library_columns: Some("title,path".into()),
        ..Default::default()
    };
    apply(&mut m, Msg::Vault(MsgVault::Started { app, error: None }));
    assert_eq!(m.state.library.columns, [Column::Title, Column::Path]);
}

#[test]
pub(super) fn cells_show_what_a_row_says_in_words() {
    let list = four();
    let (b, c) = (&list[1].row, &list[2].row);
    assert_eq!(cell(b, Column::Status), "Complete");
    assert_eq!(cell(b, Column::Familiarity), "76 %");
    assert_eq!(cell(c, Column::Familiarity), "–");
    assert_eq!(cell(b, Column::Stack), "Verbs");
    assert_eq!(cell(&list[3].row, Column::Stack), "–");
    assert_eq!(cell(c, Column::Reviews), "7");
    assert_eq!(cell(c, Column::Type), "card");
    assert_eq!(cell(c, Column::Priority), "medium");
    assert_eq!(cell(c, Column::Due), "–");
    assert_eq!(cell(c, Column::Tags), "–");
    assert_eq!(cell(c, Column::Path), "french/3.md");
}
