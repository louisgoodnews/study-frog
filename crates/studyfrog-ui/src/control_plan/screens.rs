//! The plans of the board, diary and reports commands. Each opens its screen first (the screen loads
//! its data in the background), then makes the clicks: a card's column and title, a new entry's
//! fields and its save, the report tab.
use crate::msg::MsgVault;

use crate::control_cmd::Command;
use crate::control_cmd::board::BoardCmd;
use crate::control_cmd::diary::{DiaryCmd, DiaryNew};
use crate::control_cmd::wizard::{SpeechOp, StepOp, WizardCmd};
use crate::control_plan::Plan;
use crate::diary_msg::DiaryMsg;
use crate::explorer_ui::ExplorerMsg;
use crate::kanban_msg::BoardMsg;
use crate::msg::Msg;
use crate::state::{Screen, State};
use crate::view::wizard::speech::SpeechMsg;
use crate::view::wizard::types::WizardMsg;

/// Returns the single message that navigates to the given screen.
fn open(screen: Screen) -> Vec<Msg> {
    vec![Msg::Vault(MsgVault::Navigate(screen))]
}

/// Plans a board command: listing opens the board, and add checks the title and then adds the card to the named or default column.
fn board(cmd: &BoardCmd) -> Result<Plan, String> {
    let open = open(Screen::Board);
    Ok(match cmd {
        BoardCmd::List | BoardCmd::Column(_) => vec![open],
        BoardCmd::Add { title, column } => {
            if title.trim().is_empty() {
                return Err("a card needs a title".to_owned());
            }
            let add = match column {
                Some(name) => BoardMsg::AddTo(name.clone()),
                None => BoardMsg::Add,
            };
            vec![
                open,
                vec![
                    Msg::Board(BoardMsg::NewTitle(title.clone())),
                    Msg::Board(add),
                ],
            ]
        }
    })
}

/// The new entry: the editor opens on its day, the fields are typed, then it is saved.
fn diary_add(n: &DiaryNew) -> Vec<Vec<Msg>> {
    let d = Msg::Diary;
    vec![
        open(Screen::Diary),
        vec![
            d(DiaryMsg::NewEntry(n.date)),
            d(DiaryMsg::UpdateDraftTitle(n.title.clone())),
            d(DiaryMsg::UpdateDraftContent(n.text.clone())),
            d(DiaryMsg::UpdateDraftTags(n.tags.clone())),
            d(DiaryMsg::UpdateDraftStacks(n.stacks.clone())),
            d(DiaryMsg::UpdateDraftMinutes(n.minutes)),
            d(DiaryMsg::SaveDraft),
        ],
    ]
}

/// Plans a diary command: listing opens the diary, opening an entry edits it, and add plans a new entry.
fn diary(cmd: &DiaryCmd) -> Plan {
    match cmd {
        DiaryCmd::List { .. } => vec![open(Screen::Diary)],
        DiaryCmd::Open(uid) => vec![
            open(Screen::Diary),
            vec![Msg::Diary(DiaryMsg::EditEntry(*uid))],
        ],
        DiaryCmd::Add(n) => diary_add(n),
    }
}

/// Opens the reports screen and selects the given tab when one is named.
fn reports(tab: Option<crate::explorer_ui::ReportTab>) -> Plan {
    let mut phases = vec![open(Screen::Reports)];
    if let Some(tab) = tab {
        phases.push(vec![Msg::Explorer(ExplorerMsg::Tab(tab))]);
    }
    phases
}

/// The plan for the board, diary and reports commands; any other command has an empty plan.
pub fn plan(state: &State, cmd: &Command) -> Result<Plan, String> {
    Ok(match cmd {
        Command::Board(c) => board(c)?,
        Command::Diary(c) => diary(c),
        Command::Reports(tab) => reports(*tab),
        Command::Audit | Command::Ollama(_) => vec![vec![ollama_check()]],
        Command::Wizard(c) => wizard_checked(state, c)?,
        Command::Quit => {
            return Err("quit is for a headless instance (studyfrog app run), not a window".into());
        }
        _ => Vec::new(),
    })
}

/// The plan of a wizard word, checked against the state: a speech download needs an index of the list the
/// wizard shows (`wizard status` lists it), so any other index is refused and nothing is sent.
pub fn wizard_checked(state: &State, cmd: &WizardCmd) -> Result<Plan, String> {
    if let WizardCmd::Speech(SpeechOp::Download(index)) = cmd {
        let listed = state.wizard.speech.len();
        if *index >= listed {
            return Err(format!(
                "there is no speech model {index}; the wizard lists {listed} (indexes 0 to {})",
                listed.saturating_sub(1)
            ));
        }
    }
    Ok(wizard(cmd))
}

/// The plan of one wizard word (STORY-0212, DEC-0053). The status is read, not planned. Each word sends the message
/// its own button sends.
fn wizard(cmd: &WizardCmd) -> Plan {
    let msg = match cmd {
        WizardCmd::Status => return Vec::new(),
        WizardCmd::Step(op) => wizard_step(*op),
        WizardCmd::Start => Msg::Wizard(WizardMsg::Start),
        WizardCmd::Finish => Msg::Wizard(WizardMsg::Finish),
        WizardCmd::Minilm => Msg::Wizard(WizardMsg::ConfirmMinilm),
        WizardCmd::Pull => Msg::Wizard(WizardMsg::ConfirmPull),
        WizardCmd::Speech(SpeechOp::Choose(model)) => Msg::Vault(MsgVault::SetSpeechModel(*model)),
        WizardCmd::Speech(SpeechOp::Download(index)) => {
            Msg::Wizard(WizardMsg::Speech(SpeechMsg::Confirm(*index)))
        }
    };
    vec![vec![msg]]
}

/// A move of the setup wizard, as the message its own buttons send (STORY-0212).
fn wizard_step(op: StepOp) -> Msg {
    studyfrog_logging::info!("wizard step command received: {:?}", op);
    Msg::Wizard(match op {
        StepOp::Next => WizardMsg::Next,
        StepOp::Previous => WizardMsg::Previous,
        StepOp::Skip => WizardMsg::Skip,
        StepOp::Goto(step) => WizardMsg::Goto(step),
    })
}

/// The local-model setup's check of this computer and Ollama (STORY-0206); the answer reads it.
fn ollama_check() -> Msg {
    crate::agent_types::ollama::msg(crate::agent_types::ollama::OllamaMsg::Refresh)
}
