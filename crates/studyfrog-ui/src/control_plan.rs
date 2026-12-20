//! What each control command does, as the messages a user's clicks would send. Pure: a command and
//! the state give phases; the driver applies one, lets the background work finish, then the next.
use crate::msg::MsgBrowse;
use crate::model::ui_language::LanguageMsg;
use crate::msg::MsgVault;

use studyfrog_service::create_more::NewKind;

use crate::chrome::ChromeMsg;
use crate::control_cmd::{Command, NewItemArgs, StackCmd};
use crate::history::HistoryMsg;
use crate::library_ui::LibraryMsg;
use crate::modal_types::ModalMsg;
use crate::msg::Msg;
use crate::state::{Screen, Selection, State};
use crate::transfer_types::Tab;
use crate::transfer_ui::TransferMsg;

pub mod calendar;
pub mod files;
pub mod homework;
mod item_cmds;
pub mod panels;
mod rehearse;
mod resolve;
pub mod screens;
pub mod search;
mod stacks;
mod trash;
use item_cmds::{create, item};
pub use resolve::{resolve_item, resolve_stack};
use stacks::stack;

/// Phases of messages; background work settles between phases.
pub type Plan = Vec<Vec<Msg>>;

/// The plan that opens the library at the stack in `folder`.
fn open_stack(folder: &str) -> Vec<Msg> {
    vec![
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
        Msg::Browse(MsgBrowse::Select(Selection::Stack(
            folder.trim_matches('/').to_owned(),
        ))),
    ]
}

/// Wraps a transfer message as a library message, for the plans that drive the transfer dialog.
fn transfer(m: TransferMsg) -> Msg {
    Msg::Library(LibraryMsg::Transfer(m))
}

/// The plan that chooses the interface language; a tag not in the catalogue is refused with the choices.
fn language(state: &State, tag: &Option<String>) -> Result<Plan, String> {
    let unknown = tag
        .as_ref()
        .filter(|wanted| !state.lang.sources.iter().any(|(known, _)| known == *wanted));
    if let Some(wanted) = unknown {
        let known: Vec<&str> = state.lang.sources.iter().map(|(t, _)| *t).collect();
        return Err(format!("unknown language {wanted} (auto, {})", known.join(", ")));
    }
    Ok(vec![vec![Msg::Language(LanguageMsg::Choose(tag.clone()))]])
}

/// The plan for `cmd`; commands that only read (`state`, `logs`, ...) have an empty plan.
pub fn plan_for(state: &State, cmd: &Command) -> Result<Plan, String> {
    let one = |m: Msg| Ok(vec![vec![m]]);
    match cmd {
        Command::Nav(screen) => match crate::nav::refusal(state, *screen) {
            Some(why) => Err(why),
            None => one(Msg::Vault(MsgVault::Navigate(*screen))),
        },
        Command::Back => one(Msg::Chrome(ChromeMsg::History(HistoryMsg::Back))),
        Command::Forward => one(Msg::Chrome(ChromeMsg::History(HistoryMsg::Forward))),
        Command::VaultOpen(path) => one(Msg::Vault(MsgVault::OpenRecent(path.clone()))),
        Command::VaultClose => one(Msg::Vault(MsgVault::CloseVault)),
        Command::Item(c) => item(state, c),
        Command::Stack(c) => stack(state, c),
        Command::Homework(c) => homework::plan(state, c),
        Command::Trash(c) => trash::plan(state, c),
        Command::Appearance(m) => one(Msg::Appearance(*m)),
        Command::Language(tag) => language(state, tag),
        Command::Rehearse(c) => rehearse::plan(state, c),
        Command::Query(text) => Ok(vec![vec![
            Msg::Vault(MsgVault::Navigate(Screen::Library)),
            Msg::Browse(MsgBrowse::Select(Selection::Nothing)),
            Msg::Library(LibraryMsg::Search(crate::library_search::SearchMsg::Mode(
                true,
            ))),
            Msg::Library(LibraryMsg::Search(crate::library_search::SearchMsg::Query(
                text.clone(),
            ))),
        ]]),
        Command::Search(text, focus) => search::plan(text, *focus),
        Command::Export(a) => Ok(vec![vec![
            transfer(TransferMsg::Open(Tab::Export, a.stack.clone())),
            transfer(TransferMsg::Format(a.format)),
            transfer(TransferMsg::Destination(a.dest.clone())),
            transfer(TransferMsg::Mode(a.scheduling)),
            transfer(TransferMsg::Export),
        ]]),
        Command::Import {
            path,
            stack,
            root,
            new_stack,
            preview,
        } => files::import(path, stack, *root, new_stack, *preview),
        Command::PdfFind(file, text) => files::pdf_find(file, text),
        Command::Calendar(c) => calendar::plan(c),
        Command::Screens(c) => panels::plan(state, c),
        Command::Dismiss => one(Msg::Vault(MsgVault::DismissNotice)),
        Command::CloseModal => Ok(vec![vec![
            Msg::Modal(ModalMsg::Close),
            Msg::Modal(ModalMsg::Discard),
        ]]),
        other => screens::plan(state, other),
    }
}
