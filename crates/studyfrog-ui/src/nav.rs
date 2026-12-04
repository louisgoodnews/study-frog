//! Changing screens: which ones may be left, and what each one needs loaded.
use crate::effect::EffectAssistant;
use crate::effect::EffectBrowse;
use crate::effect::EffectEditor;
use crate::effect::EffectPlanner;
use crate::effect::EffectReports;
use crate::effect::EffectVault;
use crate::msg::MsgVault;

use crate::effect::Effect;
use crate::state::{Screen, State};

/// The effects of entering `screen`, applied in place. The effects that read the screen being left are computed
/// before the screen changes. Canvas, Help and Rehearse set up their own state by value and are handled in `navigate`.
fn screen_effects(state: &mut State, screen: Screen) -> Vec<Effect> {
    let fx = match screen {
        Screen::Match => {
            state.screen = screen;
            crate::match_ui::request_load(state)
        }
        Screen::Graph => vec![Effect::Editor(EffectEditor::LoadGraph)],
        Screen::Calendar => vec![
            Effect::Planner(EffectPlanner::LoadSessions),
            Effect::Planner(EffectPlanner::ExamSched(
                crate::planner::exam_sched::ExamSchedEffect::LoadPlans,
            )),
            Effect::LoadHomework,
        ],
        Screen::Homework => vec![Effect::LoadHomework],
        Screen::Classroom => crate::classroom_ui::saved::refresh(),
        Screen::Folders => vec![
            Effect::Folders(crate::folders_types::FolderEffect::Scan),
            Effect::Browse(EffectBrowse::LoadLibrary),
            crate::pdf_library_ui::load(),
        ],
        Screen::Home | Screen::Library => vec![
            Effect::Vault(EffectVault::LoadHome),
            Effect::Planner(EffectPlanner::LoadSessions),
            Effect::Planner(EffectPlanner::ExamSched(
                crate::planner::exam_sched::ExamSchedEffect::LoadPlans,
            )),
            Effect::Folders(crate::folders_types::FolderEffect::Scan),
            crate::pdf_library_ui::load(),
        ],
        Screen::Agent => vec![
            Effect::Assistant(EffectAssistant::LoadAgent),
            Effect::Agent(crate::agent_mcp_types::AgentEffect::LoadMcp),
            Effect::Agent(crate::agent_mcp_types::AgentEffect::LoadServers),
            Effect::Help(crate::help_types::HelpEffect::Load),
        ],
        Screen::Reports => {
            let ask = crate::explorer_ui::refresh(state);
            vec![Effect::Reports(EffectReports::BuildReports), ask]
        }
        Screen::Settings => vec![Effect::Reports(EffectReports::BuildReports)],
        Screen::Prompts => vec![Effect::Assistant(EffectAssistant::LoadAgent)],
        Screen::Diary => vec![Effect::Diary(crate::diary_types::DiaryEffect::LoadEntries)],
        Screen::Achievements => vec![Effect::Reports(EffectReports::CheckAchievements)],
        Screen::Board => vec![Effect::Planner(EffectPlanner::LoadBoard)],
        _ => Vec::new(),
    };
    state.screen = screen;
    fx
}

/// Go to `screen` if allowed, asking for whatever data it shows.
pub fn navigate(state: State, screen: Screen) -> (State, Vec<Effect>) {
    let state = if screen == Screen::Editor {
        state
    } else {
        let then = crate::msg::Msg::Vault(MsgVault::Navigate(screen));
        let (state, waiting) = crate::editor_save::flush_before(state, then);
        if let Some(effects) = waiting {
            return (state, effects);
        }
        state
    };
    let allowed = (screen == Screen::Welcome || screen == Screen::Help || state.vault.is_some())
        && (screen == Screen::Editor || !crate::editor::has_unsaved_changes(&state));
    if !allowed {
        return (state, Vec::new());
    }
    // Entering the rehearse screen from another one is a new setup, which starts from Spaced (BUG-0054).
    let state = if screen == Screen::Rehearse && state.screen != Screen::Rehearse {
        crate::setup::start_setup(state)
    } else {
        state
    };
    match screen {
        Screen::Canvas => crate::canvas::flow::enter(State { screen, ..state }),
        Screen::Help => {
            let page = crate::help_ui::current(&state.help);
            crate::help_ui::open_at(state, page)
        }
        Screen::Rehearse => crate::setup::refresh_preview(State { screen, ..state }),
        _ => {
            let mut state = state;
            let fx = screen_effects(&mut state, screen);
            (state, fx)
        }
    }
}
