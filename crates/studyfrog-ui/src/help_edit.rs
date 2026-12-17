//! Writing the user's own help pages: new, copied from a supplied page, edited, renamed and deleted. Pure.

use studyfrog_service::help::{PageRef, UserPage, title_of};
use studyfrog_service::help_user::{free_name, name_problem};

use crate::effect::Effect;
use crate::help_types::{HelpEffect, HelpMsg, PageEdit};
use crate::help_ui::{current, show, text_of};
use crate::state::{Notice, NoticeKind, State};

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
fn start(state: &mut State, edit: PageEdit) {
    if state.vault.is_none() {
        state.notice = Some(Notice {
            kind: NoticeKind::Error,
            text: "Open a vault first: your own help pages are kept in it.".to_owned(),
        });
        return;
    }
    state.help.edit = Some(edit);
    state.help.ask_delete = false;
}

/// Creates a new user help page with a free name and starts editing it.
fn new_page(state: &mut State) -> Vec<Effect> {
    let name = free_name("My page", &state.help.user);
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
fn copy_page(state: &mut State) -> Vec<Effect> {
    let page = current(&state.help);
    let Some(text) = text_of(&state.help, &page).map(str::to_owned) else {
        return Vec::new();
    };
    let title = title_of(&text, "Page").to_owned();
    let name = free_name(&format!("{title} (my copy)"), &state.help.user);
    let edit = PageEdit {
        name,
        text,
        ..PageEdit::default()
    };
    start(state, edit);
    Vec::new()
}

/// Starts editing the current help page when it is a user page; supplied pages are read-only.
fn edit_page(state: &mut State) -> Vec<Effect> {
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
fn change(state: &mut State, f: impl FnOnce(&mut PageEdit)) {
    if let Some(edit) = state.help.edit.as_mut() {
        edit.problem = None;
        f(edit);
    }
}

/// Saves the open help page edit unless a save is already running.
fn save(state: &mut State) -> Vec<Effect> {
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

/// Stores the user pages after a save, or records the problem the save reported.
fn saved(state: &mut State, result: Result<Vec<UserPage>, String>) -> Vec<Effect> {
    let Some(edit) = state.help.edit.clone() else {
        return Vec::new();
    };
    match result {
        Ok(user) => {
            let page = PageRef::User(edit.name.trim().to_owned());
            state.help.user = user;
            state.help.edit = None;
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: format!("Saved \"{}\".", edit.name.trim()),
            });
            state.help = show(state.help.clone(), page, edit.original.is_none());
        }
        Err(e) => change(state, |ed| {
            ed.saving = false;
            ed.problem = Some(e);
        }),
    }
    Vec::new()
}

/// Asks to delete the current help page when it is a user page.
fn delete(state: &mut State) -> Vec<Effect> {
    match current(&state.help) {
        PageRef::User(file) => vec![Effect::Help(HelpEffect::Delete(file))],
        PageRef::Supplied(_) => Vec::new(),
    }
}

/// Stores the user pages after a delete and moves to the first help page.
fn deleted(state: &mut State, result: Result<Vec<UserPage>, String>) -> Vec<Effect> {
    match result {
        Ok(user) => {
            let first = PageRef::Supplied(crate::help_ui::FIRST_PAGE.to_owned());
            state.help.user = user;
            state.help.back = Vec::new();
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: "The page was deleted.".to_owned(),
            });
            state.help = show(state.help.clone(), first, false);
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("The page could not be deleted: {e}"),
            });
        }
    }
    Vec::new()
}
