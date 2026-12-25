//! The first-run setup wizard's state, messages and effects (STORY-0212, TASK-0299). The steps and their order come
//! from `studyfrog_config::wizard`; this file holds what is on screen around them.

use studyfrog_config::wizard::{Step, Wizard};
use studyfrog_speech::choice::SpeechModel;

use crate::host::PlanView;
use crate::view::wizard::speech::SpeechMsg;

/// The wizard: whether it is open, where the user is, and what its MiniLM step has read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WizardState {
    /// The wizard is on screen; it replaces the central panel while it is open.
    pub open: bool,
    /// The step and the steps skipped; `None` until the wizard is opened.
    pub flow: Option<Wizard>,
    /// The MiniLM download plan, once the host has given it.
    pub plan: Option<PlanView>,
    /// The MiniLM files are in the models folder, as the last probe found them.
    pub minilm_installed: bool,
    /// The MiniLM download is running.
    pub downloading: bool,
    /// Why the last MiniLM download failed.
    pub download_error: Option<String>,
    /// The suggested Ollama model is being pulled now (STORY-0212).
    pub pulling: bool,
    /// Why the last Ollama pull failed.
    pub pull_error: Option<String>,
    /// The optional speech downloads, as the last probe found them (STORY-0321).
    pub speech: Vec<SpeechItem>,
    /// The speech-to-text models whose files are present, as the last probe found them (STORY-0320).
    pub speech_present: Vec<SpeechModel>,
}

/// One optional speech download on the MiniLM step: what it is, whether its files are there, and its download state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpeechItem {
    /// The plan as the wizard shows it.
    pub plan: PlanView,
    /// Every file of the plan is in its folder at the expected size.
    pub installed: bool,
    /// This download is running.
    pub downloading: bool,
    /// Why the last download failed; the next click retries it.
    pub error: Option<String>,
}

/// The wizard's messages: moves between steps, the MiniLM click, and the answers of the effects.
#[derive(Debug, Clone, PartialEq)]
pub enum WizardMsg {
    /// Open the wizard at its first optional step (first boot, and Settings).
    Start,
    /// Open the wizard directly at `step` (for example from Settings speech setup).
    OpenAt(Step),
    /// Go to the next step.
    Next,
    /// Go to the step before.
    Previous,
    /// Leave the current step as it is.
    Skip,
    /// Show this step.
    Goto(Step),
    /// Close the wizard.
    Finish,
    /// The user clicked the MiniLM download button.
    ConfirmMinilm,
    /// What the probe found.
    Probed(Probe),
    /// The MiniLM download ended: Ok, or why it did not.
    Fetched(Result<(), String>),
    /// The user clicked the download of the suggested Ollama model.
    ConfirmPull,
    /// The Ollama pull ended: Ok, or why it did not.
    Pulled(Result<(), String>),
    /// A speech download: the user's click, or the answer of its download (STORY-0321).
    Speech(SpeechMsg),
}

/// What the probe found: the MiniLM files on disk, the plan the host gives, and the speech downloads.
#[derive(Debug, Clone, PartialEq)]
pub struct Probe {
    /// The MiniLM files are in the models folder.
    pub minilm_installed: bool,
    /// The download plan, when the host provides one.
    pub plan: Option<PlanView>,
    /// The speech downloads, each with whether its files are in place.
    pub speech: Vec<SpeechItem>,
    /// The speech-to-text models whose files are present under the models folder (STORY-0320).
    pub speech_present: Vec<SpeechModel>,
}

/// Work the wizard asks the worker for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WizardEffect {
    /// Read the MiniLM files, the download plan and the speech files.
    Probe,
    /// Download MiniLM. Sent only after the user's click.
    FetchMinilm,
    /// Pull this model into the local Ollama service. Sent only after the user's click.
    PullModel(String),
    /// Download this speech model (its index in the host's list). Sent only after the user's click (STORY-0321).
    FetchSpeech(usize),
}

/// The flow the wizard is on, or the first optional step when it has not been opened.
pub fn flow_of(w: &WizardState) -> Wizard {
    w.flow
        .clone()
        .unwrap_or_else(studyfrog_config::wizard::start)
}

/// The step's name in the control protocol and the log.
pub fn name_of(step: Step) -> &'static str {
    match step {
        Step::Vault => "vault",
        Step::LocalModel => "local_model",
        Step::RemoteProvider => "remote_provider",
        Step::Minilm => "minilm",
        Step::Summary => "summary",
    }
}

/// The key of the step's title on screen.
pub fn title_key(step: Step) -> &'static str {
    match step {
        Step::Vault => "wizard-step-vault",
        Step::LocalModel => "wizard-step-local-model",
        Step::RemoteProvider => "wizard-step-remote-provider",
        Step::Minilm => "wizard-step-minilm",
        Step::Summary => "wizard-step-summary",
    }
}
