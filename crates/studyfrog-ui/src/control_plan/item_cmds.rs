//! Control plans for one item: create it, open it, edit, colour, delete or move it.

use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::BulkEdit;
use studyfrog_service::create_more::NewKind;

use crate::control_cmd::{EditTarget, ItemCmd, NewItemArgs};
use crate::library_bulk::BulkMsg;
use crate::library_ui::LibraryMsg;
use crate::modal_types::{Field, ModalMsg};
use crate::msg::MsgBrowse;
use crate::msg::MsgEditor;
use crate::msg::{EditAction, Msg};
use crate::state::State;

use super::{Plan, resolve_item, resolve_stack};

/// The plan that opens the new-item dialog and fills it in from `a`, then submits it.
pub(super) fn create(state: &State, a: &NewItemArgs) -> Result<Plan, String> {
    if let Some(folder) = &a.stack {
        resolve_stack(state, folder)?;
    }
    let m = |x| Msg::Modal(x);
    let mut msgs = vec![
        m(ModalMsg::OpenCreate),
        m(ModalMsg::SetKind(a.kind)),
        m(ModalMsg::SetParent(a.stack.clone())),
        m(ModalMsg::Edit(Field::Title, a.title.clone())),
    ];
    // Only a question has an answer type (STORY-0223); other kinds keep their message list unchanged.
    if a.kind == NewKind::Question {
        msgs.insert(2, m(ModalMsg::SetAnswerType(a.answer_type)));
    }
    if a.kind != NewKind::Stack {
        msgs.push(m(ModalMsg::Edit(Field::Text, a.text.clone())));
        msgs.push(m(ModalMsg::Edit(Field::Answer, a.answer.clone())));
        msgs.push(m(ModalMsg::Edit(Field::Tags, a.tags.clone())));
    }
    msgs.push(m(ModalMsg::Submit));
    Ok(vec![msgs])
}

/// The edit action for the field or title or tags a command names, with its new value.
fn edit_action(target: &EditTarget, value: &str) -> EditAction {
    match target {
        EditTarget::Title => EditAction::Title(value.to_owned()),
        EditTarget::Tags => EditAction::Tags(value.to_owned()),
        EditTarget::Field(i) => EditAction::Field(*i, value.to_owned()),
    }
}

/// A plan that opens the item's page, then applies the edits and saves it.
fn on_page(uid: Uid, then: Vec<EditAction>) -> Plan {
    let mut second: Vec<Msg> = then
        .into_iter()
        .map(|e| Msg::Editor(MsgEditor::Edit(e)))
        .collect();
    second.push(Msg::Editor(MsgEditor::SaveClicked));
    vec![vec![Msg::Browse(MsgBrowse::OpenItem(uid))], second]
}

/// The plan for one item command: each names its item by ULID or key, and the plan fails if it is unknown.
pub(super) fn item(state: &State, cmd: &ItemCmd) -> Result<Plan, String> {
    let uid = |name: &str| resolve_item(state, name);
    Ok(match cmd {
        ItemCmd::Create(a) => return create(state, a),
        ItemCmd::Open(name) => vec![vec![Msg::Browse(MsgBrowse::OpenItem(uid(name)?))]],
        ItemCmd::Edit(name, target, value) => on_page(uid(name)?, vec![edit_action(target, value)]),
        ItemCmd::Color(name, color) => on_page(uid(name)?, vec![EditAction::Color(color.clone())]),
        ItemCmd::Delete(name) => vec![
            vec![Msg::Browse(MsgBrowse::OpenItem(uid(name)?))],
            vec![
                Msg::Editor(MsgEditor::Edit(EditAction::AskDelete(true))),
                Msg::Editor(MsgEditor::Edit(EditAction::ConfirmDelete)),
            ],
        ],
        ItemCmd::Move(name, folder) => {
            resolve_stack(state, folder)?;
            let edit = BulkEdit::MoveTo(folder.trim_matches('/').to_owned());
            vec![vec![Msg::Library(LibraryMsg::Bulk(BulkMsg::MoveOne(
                uid(name)?,
                edit,
            )))]]
        }
    })
}
