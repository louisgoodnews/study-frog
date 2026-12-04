//! The pure update function: `(State, Msg) -> (State, Vec<Effect>)`. No I/O, no clock, no egui.

use crate::effect::Effect;
use crate::msg::{Msg, MsgReports};
use crate::state::State;

mod browse;
mod import;
mod rehearsal;
mod vault;

/// Advance the state by one message. Every new notice also goes to the notification list.
pub fn update(state: State, msg: Msg) -> (State, Vec<Effect>) {
    crate::hooks::around(state, msg, step)
}

/// Routes one message to the code of its family. Each family is one arm, or one function when its
/// messages go to more than one place.
fn step(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Vault(m) => vault::vault(state, m),
        Msg::Browse(m) => browse::browse(state, m),
        m @ Msg::Editor(_) => crate::editor::update(state, m),
        m @ Msg::Graph(_) => crate::graph::update(state, m),
        Msg::Rehearsal(m) => rehearsal::rehearsal(state, m),
        Msg::Import(m) => import::import(state, m),
        Msg::Memory(m) => crate::setup::memory::update(state, m),
        Msg::Phase2(m) => crate::setup::games::update(state, m),
        Msg::Bio(m) => crate::setup::bio::update(state, m),
        Msg::Srs(m) => crate::app_settings_ui::srs(state, m),
        Msg::Case(m) => crate::setup::case::update(state, m),
        Msg::Math(m) => crate::setup::math::update(state, m),
        Msg::MockExam(m) => crate::setup::mock_exam::update(state, m),
        Msg::Learn(m) => crate::learn_editor::update(state, m),
        Msg::Explorer(m) => crate::explorer_ui::update(state, m),
        Msg::Backup(m) => crate::backup_ui::update(state, m),
        Msg::Profile(m) => crate::profile_ui::update(state, m),
        Msg::Agent(m) => crate::agent_ui::update(state, m),
        Msg::Classroom(m) => crate::classroom_ui::update(state, m),
        Msg::Wizard(m) => crate::view::wizard::update::update(state, m),
        Msg::Prompts(m) => crate::prompts_ui::update(state, m),
        Msg::Pdf(m) => crate::pdf_ui::update(state, m),
        Msg::Diary(m) => crate::diary_ui::update_diary(state, m),
        Msg::Subjects(m) => crate::subjects_ui::update(state, m),
        Msg::Console(m) => crate::console_ui::update(state, m),
        Msg::Home(m) => crate::home_ui::update(state, m),
        Msg::Modal(m) => crate::modal::update(state, m),
        Msg::Chrome(m) => crate::chrome::update(state, m),
        Msg::Reports(MsgReports::ReportsBuilt(result)) => crate::reports::built(state, result),
        Msg::Reports(MsgReports::AchievementsChecked(result)) => {
            crate::achievements::checked(state, result)
        }
        Msg::Achievements(m) => crate::achievements::update(state, m),
        Msg::Logs(m) => crate::logs_ui::update(state, m),
        Msg::Plan(m) => crate::planner::update(state, m),
        Msg::Homework(m) => crate::homework_update::update(state, m),
        Msg::Board(m) => crate::kanban::update(state, m),
        Msg::ReadingTest(m) => crate::reading_test::update(state, m),
        Msg::SettingsTab(m) => crate::app_settings_ui::update(state, m),
        Msg::Library(m) => crate::library_ui::update(state, m),
        Msg::Folders(m) => crate::folders_ui::update(state, m),
        Msg::Recall(m) => crate::recall_ui::update(state, m),
        Msg::Help(m) => crate::help_ui::update(state, m),
        Msg::Exam(m) => crate::exam_ui::update(state, m),
        Msg::Appearance(m) => crate::appearance_ui::update(state, m),
        Msg::RehearsalEdit(m) => crate::rehearsal_edit::update(state, m),
        Msg::Canvas(m) => crate::canvas_ui::update(state, m),
        Msg::Match(m) => crate::match_ui::update(state, m),
    }
}
