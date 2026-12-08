//! The setup wizard's commands of the control protocol (STORY-0212, DEC-0053): `wizard status`, the steps, the
//! starts and finish, and the downloads. A download is started only by its own word, never by a step.

use studyfrog_config::wizard::Step;
use studyfrog_speech::choice::SpeechModel;

/// What `wizard ...` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WizardCmd {
    /// Whether the wizard is open, the step it is on, each step's status, and its downloads.
    Status,
    /// Move the wizard through its steps.
    Step(StepOp),
    /// Open the wizard at its first optional step.
    Start,
    /// Close the wizard.
    Finish,
    /// Download the MiniLM files (the button on the MiniLM step).
    Minilm,
    /// Pull the suggested Ollama model (the button on the local model step).
    Pull,
    /// Choose the speech model, or download one of the speech models by its index in the status.
    Speech(SpeechOp),
}

/// A move of the wizard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOp {
    /// The next step.
    Next,
    /// The step before.
    Previous,
    /// Leave the current step as it is.
    Skip,
    /// Show this step.
    Goto(Step),
}

/// A speech-model word of the wizard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechOp {
    /// Save this model as the one the user chose.
    Choose(SpeechModel),
    /// Download the speech model at this index (from `wizard status`, from 0).
    Download(usize),
}
