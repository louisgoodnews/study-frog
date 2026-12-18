//! `wizard ...` words of the control protocol (STORY-0212, DEC-0053): the status, the steps, the start and finish,
//! the downloads, and the speech-model choice.

use studyfrog_config::wizard::Step;
use studyfrog_speech::choice::SpeechModel;

use crate::control_cmd::Command;
use crate::control_cmd::wizard::{SpeechOp, StepOp, WizardCmd};

/// Parse the words after `wizard`.
pub fn parse(rest: &[String]) -> Result<Command, String> {
    let word = |i: usize| rest.get(i).map_or("", String::as_str);
    let cmd = match word(0) {
        "" | "status" => WizardCmd::Status,
        "step" => WizardCmd::Step(step_op(&rest[1..])?),
        "start" => WizardCmd::Start,
        "finish" => WizardCmd::Finish,
        "minilm" if word(1) == "download" => WizardCmd::Minilm,
        "ollama" if word(1) == "pull" => WizardCmd::Pull,
        "speech" => WizardCmd::Speech(speech_op(&rest[1..])?),
        other => {
            return Err(format!(
                "wizard has status, step, start, finish, minilm download, ollama pull and speech (not {other})"
            ));
        }
    };
    Ok(Command::Wizard(cmd))
}

/// Parses a wizard step command: next, previous or back, skip, or goto with a step name.
fn step_op(words: &[String]) -> Result<StepOp, String> {
    Ok(match words.first().map(String::as_str) {
        Some("next") => StepOp::Next,
        Some("previous" | "back") => StepOp::Previous,
        Some("skip") => StepOp::Skip,
        Some("goto") => StepOp::Goto(step_named(words.get(1).map_or("", String::as_str))?),
        Some(other) => {
            return Err(format!(
                "wizard step has next, previous, skip and goto (not {other})"
            ));
        }
        None => return Err("wizard step needs next, previous, skip or goto <step>".to_owned()),
    })
}

/// `speech choose parakeet|whisper` or `speech download <index>`.
fn speech_op(words: &[String]) -> Result<SpeechOp, String> {
    let word = words.get(1).map_or("", String::as_str);
    match words.first().map(String::as_str) {
        Some("choose") => Ok(SpeechOp::Choose(model_named(word)?)),
        Some("download") => word.parse::<usize>().map(SpeechOp::Download).map_err(|_| {
            format!("speech download needs the item index from wizard status, not {word:?}")
        }),
        _ => Err("wizard speech has choose parakeet|whisper and download <index>".to_owned()),
    }
}

/// The speech model a word names: parakeet or whisper.
fn model_named(word: &str) -> Result<SpeechModel, String> {
    match word {
        "parakeet" => Ok(SpeechModel::Parakeet),
        "whisper" => Ok(SpeechModel::Whisper),
        other => Err(format!("unknown speech model {other} (parakeet, whisper)")),
    }
}

/// The step a name stands for: local_model, remote_provider, minilm or summary.
fn step_named(word: &str) -> Result<Step, String> {
    Ok(match word {
        "local_model" | "local" => Step::LocalModel,
        "remote_provider" | "remote" => Step::RemoteProvider,
        "minilm" => Step::Minilm,
        "summary" => Step::Summary,
        "vault" => return Err("the vault is chosen before the wizard starts".to_owned()),
        other => {
            return Err(format!(
                "unknown step {other} (local_model, remote_provider, minilm, summary)"
            ));
        }
    })
}
