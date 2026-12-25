use super::*;
use crate::model::ui_language::{label, label_args};

/// Applies a message about writing pages to the state and returns its effects.
pub(crate) fn apply(state: &mut State, msg: HelpMsg) -> Vec<Effect> {
    match msg {
        HelpMsg::New => new_page(state),
        HelpMsg::Copy => copy_page(state),
        HelpMsg::Edit => edit_page(state),
        HelpMsg::EditName(name) => {
            change(state, |e| e.name = name);
            Vec::new()
        }
        HelpMsg::EditText(text) => {
            change(state, |e| e.text = text);
            Vec::new()
        }
        HelpMsg::Save => save(state),
        HelpMsg::Cancel => {
            state.help.edit = None;
            Vec::new()
        }
        HelpMsg::Saved(result) => saved(state, result),
        HelpMsg::AskDelete(on) => {
            state.help.ask_delete = on;
            Vec::new()
        }
        HelpMsg::Delete => delete(state),
        HelpMsg::Deleted(result) => deleted(state, result),
        _ => Vec::new(),
    }
}

/// Starts editing a help page, or reports that a vault must be open first.
pub(in super::super) fn start(state: &mut State, edit: PageEdit) {
    if state.vault.is_none() {
        state.notice = Some(Notice {
            kind: NoticeKind::Error,
            text: label(&state.lang, "ui-misc-help-need-vault").into_owned(),
        });
        return;
    }
    state.help.edit = Some(edit);
    state.help.ask_delete = false;
}

/// Creates a new user help page with a free name and starts editing it.
pub(in super::super) fn new_page(state: &mut State) -> Vec<Effect> {
    let default_name = label(&state.lang, "ui-misc-help-default-page-name");
    let name = free_name(default_name.as_ref(), &state.help.user);
    let text = format!(
        "# {name}

"
    );
    let edit = PageEdit {
        name,
        text,
        ..PageEdit::default()
    };
    start(state, edit);
    Vec::new()
}

/// Copies the text of the current help page into a new user page.
pub(in super::super) fn copy_page(state: &mut State) -> Vec<Effect> {
    let page = current(&state.help);
    let Some(text) = text_of(&state.help, &page).map(str::to_owned) else {
        return Vec::new();
    };
    let fallback = label(&state.lang, "ui-misc-help-fallback-title");
    let title = title_of(&text, fallback.as_ref()).to_owned();
    let copy_label = label_args(&state.lang, "ui-misc-help-copy-name", &[("title", &title)]);
    let name = free_name(&copy_label, &state.help.user);
    let edit = PageEdit {
        name,
        text,
        ..PageEdit::default()
    };
    start(state, edit);
    Vec::new()
}

/// Starts editing the current help page when it is a user page; supplied pages are read-only.
pub(in super::super) fn edit_page(state: &mut State) -> Vec<Effect> {
    let PageRef::User(file) = current(&state.help) else {
        return Vec::new(); // supplied pages are read-only
    };
    let Some(page) = state.help.user.iter().find(|u| u.file == file).cloned() else {
        return Vec::new();
    };
    let edit = PageEdit {
        original: Some(page.file.clone()),
        name: page.file,
        text: page.text,
        ..PageEdit::default()
    };
    start(state, edit);
    Vec::new()
}

/// Applies a change to the open help page edit and clears its last problem.
pub(in super::super) fn change(state: &mut State, f: impl FnOnce(&mut PageEdit)) {
    if let Some(edit) = state.help.edit.as_mut() {
        edit.problem = None;
        f(edit);
    }
}

/// Saves the open help page edit unless a save is already running.
pub(in super::super) fn save(state: &mut State) -> Vec<Effect> {
    let Some(edit) = state.help.edit.clone().filter(|e| !e.saving) else {
        return Vec::new();
    };
    if let Some(why) = name_problem(&edit.name) {
        change(state, |e| e.problem = Some(why.to_owned()));
        return Vec::new();
    }
    let effect = Effect::Help(HelpEffect::Save {
        old: edit.original.clone(),
        name: edit.name.trim().to_owned(),
        text: edit.text.clone(),
    });
    state.help.edit = Some(PageEdit {
        saving: true,
        ..edit
    });
    vec![effect]
}
