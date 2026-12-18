use super::*;

/// Default state for the diary module.
pub fn diary_state_default() -> DiaryState {
    DiaryState {
        selected_date: Date {
            year: 2026,
            month: 11,
            day: 4,
        },
        view_mode: DiaryViewMode::List,
        filter_stack: None,
        filter_rating_scale: None,
        filter_min_rating: None,
        search_query: String::new(),
        active_entry: None,
        entries: Vec::new(),
        hint_dismissed: false,
        settings: diary_settings_default(),
        custom_scale_draft: None,
        delete_pending: None,
    }
}

impl Default for DiaryState {
    fn default() -> Self {
        diary_state_default()
    }
}

/// Create a new blank draft for `date`.
pub fn new_draft(date: Date) -> DiaryEditDraft {
    DiaryEditDraft {
        uid: None,
        path: None,
        date,
        title: String::new(),
        study_minutes: None,
        tags: String::new(),
        ratings: BTreeMap::new(),
        stacks: String::new(),
        items: Vec::new(),
        runs: Vec::new(),
        exams: Vec::new(),
        content: String::new(),
        is_dirty: false,
    }
}

/// Create a draft from an existing stored entry.
pub fn draft_from_entry(e: &StoredDiaryEntry) -> DiaryEditDraft {
    DiaryEditDraft {
        uid: Some(e.uid),
        path: Some(e.path.clone()),
        date: e.date,
        title: e.title.clone(),
        study_minutes: e.study_minutes,
        tags: e.tags.join(", "),
        ratings: e.ratings.clone(),
        stacks: e.stacks.join(", "),
        items: e.items.clone(),
        runs: e.runs.clone(),
        exams: e.exams.clone(),
        content: e.content.clone(),
        is_dirty: false,
    }
}
