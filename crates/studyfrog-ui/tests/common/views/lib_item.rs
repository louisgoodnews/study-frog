use super::*;

/// A row of the library list for tests: a card in the "french" stack with plain values.
pub fn lib_item(n: u128, title: &str) -> studyfrog_service::library_rows::LibraryItem {
    use studyfrog_core::plan::ItemKind;
    use studyfrog_core::priority::Priority;
    use studyfrog_core::query_eval::Row;
    use studyfrog_core::status::Status;
    studyfrog_service::library_rows::LibraryItem {
        references: Vec::new(),
        color: None,
        uid: Uid(n),
        row: Row {
            path: format!("french/{n}.md"),
            title: title.into(),
            body: String::new(),
            kind: ItemKind::Card,
            status: Status::New,
            stacks: vec!["french".into(), "French".into()],
            also_in: Vec::new(),
            subjects: Vec::new(),
            teachers: Vec::new(),
            tags: Vec::new(),
            priority: Priority::Medium,
            difficulty: None,
            familiarity: None,
            due_day: None,
            reviews: 0,
            created_day: None,
            updated_day: None,
            key: None,
        },
    }
}

/// A vault whose stacks have the given uids and folders (one card each), for the rehearse setup's
/// stack picks.
pub fn vault_with_stacks(stacks: &[(u128, &str)]) -> studyfrog_ui::state::VaultInfo {
    let mut info = info();
    info.overview.stacks = stacks
        .iter()
        .map(|(uid, folder)| StackRow {
            uid: Uid(*uid),
            ..stack(folder, folder, 1, 1)
        })
        .collect();
    info
}
