//! What the control protocol lets through: each command has a class, and the policy says which
//! classes may run. Like `McpPolicy`, destructive commands are refused unless switched on.

use crate::control_cmd::board::BoardCmd;
use crate::control_cmd::calendar::CalendarCmd;
use crate::control_cmd::diary::DiaryCmd;
use crate::control_cmd::screens::{AssistantCmd, MatchCmd, ScreenCmd, SettingsCmd};
use crate::control_cmd::ui::UiCmd;
use crate::control_cmd::wizard::WizardCmd;
use crate::control_cmd::{Command, HomeworkCmd, ItemCmd, RehearseCmd, StackCmd, TrashCmd};

/// How much a command may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// Reads, navigates or changes only what is on screen.
    Read,
    /// Writes to the vault or the settings in a way that can be undone or redone.
    Write,
    /// Deletes or overwrites.
    Destructive,
}

/// What the control protocol lets through. The default lets writes through and refuses destructive
/// commands, like `McpPolicy` with writing on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlPolicy {
    /// Commands of class `Write`.
    pub allow_write: bool,
    /// Commands of class `Destructive`.
    pub allow_destructive: bool,
}

impl Default for ControlPolicy {
    fn default() -> Self {
        policy_default()
    }
}

/// Writes allowed, destructive commands refused.
pub fn policy_default() -> ControlPolicy {
    ControlPolicy {
        allow_write: true,
        allow_destructive: false,
    }
}

/// The class of a command.
pub fn class_of(cmd: &Command) -> Class {
    use Command as C;
    match cmd {
        C::Item(ItemCmd::Delete(_)) | C::Stack(StackCmd::Delete(_)) => Class::Destructive,
        C::Ui(UiCmd::Click(_) | UiCmd::Scroll { .. } | UiCmd::Resize(..)) => Class::Write,
        C::Screens(ScreenCmd::Assistant(AssistantCmd::Send(_))) => Class::Write,
        C::Screens(ScreenCmd::Settings(SettingsCmd::SlowAnswer(_))) => Class::Write,
        C::Screens(ScreenCmd::Match(MatchCmd::Start)) => Class::Write,
        C::Item(ItemCmd::Open(_)) | C::Stack(StackCmd::Open(_) | StackCmd::Settings(_)) => {
            Class::Read
        }
        C::Homework(HomeworkCmd::List | HomeworkCmd::Tab(_) | HomeworkCmd::Subject(_)) => {
            Class::Read
        }
        C::Homework(_) => Class::Write,
        C::Trash(TrashCmd::List) => Class::Read,
        C::Trash(TrashCmd::Restore(_)) => Class::Write,
        C::Trash(_) => Class::Destructive,
        C::Calendar(CalendarCmd::SessionAdd(_)) => Class::Write,
        C::Board(BoardCmd::Add { .. }) | C::Diary(DiaryCmd::Add(_)) => Class::Write,
        C::Board(_) | C::Diary(_) => Class::Read,
        C::Appearance(_) | C::Language(_) => Class::Write,
        C::Wizard(WizardCmd::Status) => Class::Read,
        C::Wizard(_) => Class::Write,
        C::PdfFind(Some(_), _) => Class::Write,
        C::Item(_) | C::Stack(_) | C::Import { .. } | C::Export(_) => Class::Write,
        C::VaultOpen(_) | C::VaultClose | C::Screenshot(_) | C::Quit => Class::Write,
        C::Rehearse(RehearseCmd::Setup(_) | RehearseCmd::Leave | RehearseCmd::Finish) => {
            Class::Read
        }
        C::Rehearse(_) => Class::Write,
        // Changes the process-wide log rules. The instance's own socket serves it without the
        // policy; a script's proxy refuses it unless destructive commands are allowed (DEC-0048).
        C::Log(crate::control_log::LogCmd::Set(_)) => Class::Destructive,
        _ => Class::Read,
    }
}

/// `Ok` when the policy lets the command through, else the reason.
pub fn allowed(policy: &ControlPolicy, cmd: &Command) -> Result<(), String> {
    match class_of(cmd) {
        Class::Read => Ok(()),
        Class::Write if policy.allow_write => Ok(()),
        Class::Destructive if policy.allow_destructive => Ok(()),
        Class::Write => Err("writing is switched off (start without --control-read-only)".into()),
        Class::Destructive => Err(
            "destructive commands are switched off (start with --control-allow-destructive)".into(),
        ),
    }
}
