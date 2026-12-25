//! Changing screens: which ones may be left, and what each one needs loaded.
use crate::effect::EffectAssistant;
use crate::effect::EffectBrowse;
use crate::effect::EffectEditor;
use crate::effect::EffectPlanner;
use crate::effect::EffectReports;
use crate::effect::EffectVault;
use crate::msg::MsgVault;

use crate::effect::Effect;
use crate::history::localized_screen_title;
use crate::model::ui_language::label_args;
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
            let mut fx = vec![Effect::Reports(EffectReports::BuildReports), ask];
            if state.explorer.tab == crate::explorer_ui::ReportTab::Bio {
                state.bio.loaded = true;
                fx.push(Effect::Browse(EffectBrowse::LoadBio));
            }
            fx
        }
        Screen::Settings => vec![
            Effect::Reports(EffectReports::BuildReports),
            Effect::Wizard(crate::view::wizard::types::WizardEffect::Probe),
        ],
        Screen::Prompts => vec![Effect::Assistant(EffectAssistant::LoadAgent)],
        Screen::Diary => vec![Effect::Diary(crate::diary_types::DiaryEffect::LoadEntries)],
        Screen::Achievements => vec![Effect::Reports(EffectReports::CheckAchievements)],
        Screen::Board => vec![Effect::Planner(EffectPlanner::LoadBoard)],
        _ => Vec::new(),
    };
    state.screen = screen;
    fx
}

/// Why `screen` cannot be entered now, or `None` when it can. Every screen but Welcome and Help needs an open vault.
pub fn refusal(state: &State, screen: Screen) -> Option<String> {
    let open = screen == Screen::Welcome || screen == Screen::Help || state.vault.is_some();
    (!open).then(|| {
        let name = localized_screen_title(&state.lang, screen);
        label_args(&state.lang, "ui-misc-nav-need-vault", &[("screen", &name)])
    })
}

/// Go to `screen` if allowed, asking for whatever data it shows, applied in place. Leaving with unsaved
/// work waits for the save first.
pub(crate) fn navigate_in_place(state: &mut State, screen: Screen) -> Vec<Effect> {
    if screen != Screen::Editor {
        let then = crate::msg::Msg::Vault(MsgVault::Navigate(screen));
        if let Some(effects) = crate::editor_save::flush_before_in_place(state, then) {
            return effects;
        }
    }
    let allowed = refusal(state, screen).is_none()
        && (screen == Screen::Editor || !crate::editor::has_unsaved_changes(state));
    if !allowed {
        return Vec::new();
    }
    // Entering the rehearse screen from another one is a new setup, which starts from Spaced (BUG-0054).
    if screen == Screen::Rehearse && state.screen != Screen::Rehearse {
        crate::setup::start_setup_in_place(state);
    }
    match screen {
        Screen::Canvas => {
            state.screen = screen;
            crate::canvas::flow::enter_in_place(state)
        }
        Screen::Help => {
            let page = crate::help_ui::current(&state.help);
            crate::help_ui::open_at_in_place(state, page)
        }
        Screen::Rehearse => {
            state.screen = screen;
            crate::setup::refresh_preview_in_place(state)
        }
        _ => screen_effects(state, screen),
    }
}
