//! Words for rehearsal: the setup flags, the ratings and marks, and each step of a rehearsal.

use studyfrog_core::event::Difficulty;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunMode;

use crate::control_cmd::{RehearseCmd, SetupArgs};
use crate::control_words_items::{flag, numbers, split_flags};
use crate::setup::Preset;

/// The preset a `--preset` word names.
fn preset_named(word: &str) -> Result<Preset, String> {
    Ok(match word {
        "spaced" => Preset::Spaced,
        "all" | "in-order" => Preset::EverythingInOrder,
        "shuffled" => Preset::Shuffled,
        "hardest" => Preset::Hardest,
        "stalest" => Preset::Stalest,
        other => return Err(format!("unknown preset {other}")),
    })
}

/// The setup flags of `rehearse setup`: the preset, the mode, the limit and the stacks.
fn setup(words: &[String]) -> Result<SetupArgs, String> {
    let (flags, _) = split_flags(words, &[])?;
    let mode = match flag(&flags, "mode") {
        None => None,
        Some("flip") => Some(RunMode::Flip),
        Some("answer") => Some(RunMode::Answer),
        Some("exam") => Some(RunMode::Exam),
        Some(other) => return Err(format!("unknown mode {other} (flip, answer, exam)")),
    };
    Ok(SetupArgs {
        preset: flag(&flags, "preset").map(preset_named).transpose()?,
        mode,
        limit: flag(&flags, "limit").map(str::to_owned),
        stacks: flags
            .iter()
            .filter(|(n, _)| *n == "stack")
            .map(|(_, v)| (*v).to_owned())
            .collect(),
    })
}

/// The rating a word names: again, hard, good or easy, or their numbers 1 to 4.
fn rating(word: &str) -> Result<Rating, String> {
    Ok(match word {
        "again" | "1" => Rating::Again,
        "hard" | "2" => Rating::Hard,
        "good" | "3" => Rating::Good,
        "easy" | "4" => Rating::Easy,
        other => return Err(format!("unknown rating {other} (again, hard, good, easy)")),
    })
}

/// The format a word names: card or question (STORY-0329).
fn fit_format(word: &str) -> Result<studyfrog_core::format_fit::FitFormat, String> {
    studyfrog_core::format_fit::fit_format_from_name(word)
        .ok_or_else(|| format!("unknown format {word} (card, question)"))
}

/// The difficulty mark a word names: easy, medium or difficult.
fn mark(word: &str) -> Result<Difficulty, String> {
    Ok(match word {
        "easy" => Difficulty::Easy,
        "medium" => Difficulty::Medium,
        "difficult" | "hard" => Difficulty::Difficult,
        other => return Err(format!("unknown mark {other} (easy, medium, difficult)")),
    })
}

/// The `rehearse` command for the words after `rehearse`: its step and that step's arguments.
pub(super) fn rehearse(words: &[String]) -> Result<RehearseCmd, String> {
    let arg = |what| {
        words
            .get(1)
            .map(String::as_str)
            .ok_or(format!("missing {what}"))
    };
    Ok(match words.first().map(String::as_str).unwrap_or("") {
        "setup" => RehearseCmd::Setup(setup(&words[1..])?),
        "start" => RehearseCmd::Start,
        "flip" | "reveal" => RehearseCmd::Flip,
        "answer" => RehearseCmd::Answer(words[1..].join(" ")),
        "rate" => RehearseCmd::Rate(rating(arg("rating")?)?),
        "mark" => RehearseCmd::Mark(mark(arg("mark")?)?),
        "skip" => RehearseCmd::Skip,
        "convert" => RehearseCmd::Convert(fit_format(arg("format")?)?),
        "hint" => RehearseCmd::Hint,
        "pause" => RehearseCmd::Pause,
        "resume" => RehearseCmd::Resume,
        "stop" | "abort" => RehearseCmd::Stop,
        "leave" => RehearseCmd::Leave,
        "type" => RehearseCmd::Type(words[1..].join(" ")),
        "submit" => RehearseCmd::Submit,
        "choose" => RehearseCmd::Choose(numbers(&words[1..])?),
        "finish" => RehearseCmd::Finish,
        "speech" => RehearseCmd::Speech(crate::control_cmd::speech::parse(&words[1..])?),
        other => return Err(format!("unknown rehearse step {other:?}")),
    })
}
