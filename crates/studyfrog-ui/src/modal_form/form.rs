//! The create dialog's form: its defaults, the complexity warning and what it cannot submit yet.

use studyfrog_core::civil::parse_date;
use studyfrog_service::create_more::NewKind;

use crate::modal_types::CreateForm;
use crate::state::{Selection, State};
use crate::view::choice_body::AnswerType;

/// The stack the form starts in: the selected stack, else the vault's first one.
pub(crate) fn default_parent(state: &State) -> Option<String> {
    match &state.browser.selection {
        Selection::Stack(f) => Some(f.clone()),
        _ => state
            .vault
            .as_ref()
            .and_then(|v| v.overview.stacks.first().map(|s| s.folder.clone())),
    }
}

/// A blank create form: the given kind, or a card when the vault has stacks, else a stack.
pub(crate) fn form_new(state: &State, kind: Option<NewKind>) -> CreateForm {
    let has_stacks = state
        .vault
        .as_ref()
        .is_some_and(|v| !v.overview.stacks.is_empty());
    CreateForm {
        kind: kind.unwrap_or(if has_stacks {
            NewKind::Card
        } else {
            NewKind::Stack
        }),
        title: String::new(),
        text: String::new(),
        answer: String::new(),
        hint: String::new(),
        tags: String::new(),
        parent: default_parent(state),
        also_in: None,
        another: false,
        error: None,
        busy: false,
        due: String::new(),
        reminders: vec![1440],
        priority: studyfrog_core::priority::Priority::Medium,
        difficulty: studyfrog_core::event::Difficulty::Difficult,
        confirm_discard: false,
        is_stack: true,
        answer_type: AnswerType::Open,
        complexity_warning: None,
        complexity_dismissed: false,
    }
}

/// Set the complexity warning from the profile, unless it is dismissed or the kind is not a card or question.
pub(crate) fn refresh_complexity(
    mut f: CreateForm,
    profile: Option<&studyfrog_report::complexity_baseline::RetentionComplexityProfile>,
) -> CreateForm {
    if f.complexity_dismissed
        || !matches!(
            f.kind,
            studyfrog_service::create_more::NewKind::Card
                | studyfrog_service::create_more::NewKind::Question
        )
    {
        f.complexity_warning = None;
        return f;
    }
    f.complexity_warning = profile
        .and_then(|p| {
            studyfrog_report::complexity_baseline::check_wip_complexity(p, &f.text, &f.answer)
        })
        .map(|w| w.reason);
    f
}

/// Why the form cannot be submitted yet, in words for the user.
pub fn problem(f: &CreateForm) -> Option<&'static str> {
    let blank = |s: &str| s.trim().is_empty();
    if !blank(&f.due) && parse_date(f.due.trim()).is_none() {
        return Some("The due date must look like 2026-12-31.");
    }
    match f.kind {
        NewKind::Stack | NewKind::Note if blank(&f.title) => Some("Give it a title."),
        NewKind::Card if blank(&f.text) || blank(&f.answer) => {
            Some("A card needs a front and a back.")
        }
        NewKind::Question
            if blank(&f.text) || (f.answer_type == AnswerType::Open && blank(&f.answer)) =>
        {
            Some("A question needs a prompt and a reference answer.")
        }
        NewKind::Stack | NewKind::Note => None,
        _ if f.parent.is_none() => Some("Choose the stack it goes into."),
        _ => None,
    }
}
