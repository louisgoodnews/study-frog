//! Turning the create dialog's form into the body, answer, tags, due date and import effect it submits.

use studyfrog_core::civil::parse_date;
use studyfrog_service::create_more::NewKind;
use studyfrog_service::track::{DEFAULT_DUE_MINUTE, DueDate};

use crate::effect::EffectImport;
use crate::modal_types::CreateForm;
use crate::view::choice_body::{AnswerType, answer_type_name, create_body, option_count};

/// The body the dialog submits: a question's prompt with the option template of its answer type.
pub(crate) fn body_of(f: &CreateForm) -> String {
    if f.kind != NewKind::Question {
        return f.text.clone();
    }
    create_body(&f.text, f.answer_type)
}

/// The reference answer the dialog submits: none for a choice question, whose answers are its options.
pub(crate) fn answer_of(f: &CreateForm) -> String {
    if f.kind == NewKind::Question && f.answer_type != AnswerType::Open {
        return String::new();
    }
    f.answer.clone()
}

/// The effect that creates the item the dialog holds; logs a choice item when one is created.
pub(crate) fn create_effect(f: &CreateForm) -> EffectImport {
    let text = body_of(f);
    if f.kind == NewKind::Question && f.answer_type != AnswerType::Open {
        let options = option_count(&text);
        studyfrog_logging::info!(
            "choice item created: {} with {} option line(s)",
            answer_type_name(f.answer_type),
            options,
        );
    }
    EffectImport::CreateItem {
        kind: f.kind,
        title: f.title.trim().to_owned(),
        text,
        answer: answer_of(f),
        hint: f.hint.clone(),
        tags: tags_of(&f.tags),
        parent: f.parent.clone(),
        also_in: f.also_in.clone(),
        due: due_of(f),
        choices: (
            Some(f.priority),
            (f.kind != NewKind::Stack).then_some(f.difficulty),
        ),
        answer_type: f.answer_type,
    }
}

/// The minute list with `minutes` added when absent, or removed when present; sorted.
pub(crate) fn toggled(list: &[u32], minutes: u32) -> Vec<u32> {
    let mut out: Vec<u32> = list.iter().copied().filter(|m| *m != minutes).collect();
    if out.len() == list.len() {
        out.push(minutes);
    }
    out.sort_unstable();
    out
}

/// The comma-separated tags of a text, trimmed, without the empty ones.
pub(crate) fn tags_of(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The due date the form holds at the default minute with its reminders, or none when the date does not parse.
pub(crate) fn due_of(form: &CreateForm) -> Option<DueDate> {
    let date = parse_date(form.due.trim())?;
    Some(DueDate {
        date,
        minute: DEFAULT_DUE_MINUTE,
        reminders: form.reminders.clone(),
    })
}
