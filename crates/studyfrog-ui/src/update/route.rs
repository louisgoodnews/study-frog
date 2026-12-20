//! Chooses the group that handles a message. The match returns a function pointer and holds no state, so
//! `step` itself reserves almost no stack. Every message variant is listed here, and the compiler checks it.

use crate::effect::Effect;
use crate::msg::{Msg, MsgVault};
use crate::state::State;

use super::{
    browse, families_a, families_b, families_c, families_d, families_e, families_f, families_g,
};
use super::{import, rehearsal, vault};

/// One group of arms: changes the state in place for a message of its family and returns its effects.
pub(super) type Group = fn(&mut State, Msg) -> Vec<Effect>;

/// The group that handles `msg`.
pub(super) fn route(msg: &Msg) -> Group {
    match msg {
        Msg::Vault(m) => route_vault(m),
        Msg::Browse(_) => browse::browse_group,
        Msg::Editor(_) => browse::editor_group,
        Msg::Graph(_) => browse::graph_group,
        Msg::Rehearsal(_) => rehearsal::rehearsal_group,
        Msg::Import(_) => import::import_group,
        Msg::Memory(_)
        | Msg::Phase2(_)
        | Msg::Bio(_)
        | Msg::Srs(_)
        | Msg::Case(_)
        | Msg::Math(_) => families_a::setup_group,
        Msg::MockExam(_)
        | Msg::Learn(_)
        | Msg::Explorer(_)
        | Msg::Backup(_)
        | Msg::Profile(_)
        | Msg::Agent(_)
        | Msg::Trash(_) => families_b::exam_learn_group,
        Msg::Classroom(_)
        | Msg::Wizard(_)
        | Msg::Prompts(_)
        | Msg::PromptFile(_)
        | Msg::Pdf(_)
        | Msg::Diary(_)
        | Msg::Subjects(_) => families_c::people_group,
        Msg::Console(_)
        | Msg::Home(_)
        | Msg::Modal(_)
        | Msg::Chrome(_)
        | Msg::Achievements(_)
        | Msg::Logs(_) => families_d::shell_group,
        Msg::Plan(_)
        | Msg::Homework(_)
        | Msg::Board(_)
        | Msg::ReadingTest(_)
        | Msg::SettingsTab(_)
        | Msg::Library(_) => families_e::study_group,
        Msg::Folders(_)
        | Msg::Recall(_)
        | Msg::Help(_)
        | Msg::Exam(_)
        | Msg::Appearance(_)
        | Msg::Language(_)
        | Msg::RehearsalEdit(_) => families_f::tools_group,
        Msg::Canvas(_) | Msg::Match(_) | Msg::Reports(_) => families_g::canvas_group,
    }
}

/// The vault message groups.
fn route_vault(msg: &MsgVault) -> Group {
    match msg {
        MsgVault::Started { .. }
        | MsgVault::PathEdited(_)
        | MsgVault::BrowseVaultClicked
        | MsgVault::VaultFolderPicked(_)
        | MsgVault::OpenVaultClicked => vault::open_group,
        MsgVault::OpenRecent(_)
        | MsgVault::VaultOpened(_)
        | MsgVault::Navigate(_)
        | MsgVault::CloseVault
        | MsgVault::DismissNotice => vault::recent_group,
        MsgVault::Tick => vault::tick_group,
        MsgVault::RemindersDue(_)
        | MsgVault::VaultPolled(_)
        | MsgVault::AppSettingsSaved(_)
        | MsgVault::SetAnswerEngine(_)
        | MsgVault::SetChoiceGrading(_)
        | MsgVault::SetSpeechModel(_)
        | MsgVault::SetTrackViews(_) => vault::settings_group,
        MsgVault::Activity | MsgVault::TouchSeen | MsgVault::CardTypeChosen(_) => {
            vault::flags_group
        }
    }
}
