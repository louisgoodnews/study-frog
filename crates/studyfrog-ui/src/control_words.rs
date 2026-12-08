//! Words to commands: `nav home`, `item create card "Title" --text q --answer a`, `rehearse rate good`.

use studyfrog_core::event::Difficulty;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunMode;

use crate::control_cmd::{Command, ExportArgs, LogsQuery, RehearseCmd, SetupArgs};
use crate::control_words_items::{flag, item, need, numbers, split_flags, stack};

pub mod appearance;
pub mod board;
pub mod calendar;
pub mod diary;
pub mod help;
pub mod homework;
pub mod ollama;
pub mod panels;
pub mod pdf;
pub mod reports;
pub mod ui;
pub mod wizard;
use crate::{setup::Preset, state::Screen, transfer_types::Format};

/// The screen a word names, as the story and the sidebar call them.
pub fn screen_by_name(name: &str) -> Option<Screen> {
    Some(match name {
        "welcome" | "vaults" => Screen::Welcome,
        "home" => Screen::Home,
        "folders" => Screen::Folders,
        "items" | "library" | "stacks" => Screen::Library,
        "rehearse" | "rehearsal" => Screen::Rehearse,
        "calendar" => Screen::Calendar,
        "homework" => Screen::Homework,
        "board" => Screen::Board,
        "reports" => Screen::Reports,
        "diary" => Screen::Diary,
        "achievements" => Screen::Achievements,
        "graph" => Screen::Graph,
        "assistant" | "agent" => Screen::Agent,
        "prompts" => Screen::Prompts,
        "console" => Screen::Console,
        "settings" => Screen::Settings,
        "help" => Screen::Help,
        "canvas" => Screen::Canvas,
        "match" => Screen::Match,
        "classroom" => Screen::Classroom,
        _ => return None,
    })
}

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

fn rating(word: &str) -> Result<Rating, String> {
    Ok(match word {
        "again" | "1" => Rating::Again,
        "hard" | "2" => Rating::Hard,
        "good" | "3" => Rating::Good,
        "easy" | "4" => Rating::Easy,
        other => return Err(format!("unknown rating {other} (again, hard, good, easy)")),
    })
}

fn mark(word: &str) -> Result<Difficulty, String> {
    Ok(match word {
        "easy" => Difficulty::Easy,
        "medium" => Difficulty::Medium,
        "difficult" | "hard" => Difficulty::Difficult,
        other => return Err(format!("unknown mark {other} (easy, medium, difficult)")),
    })
}

fn rehearse(words: &[String]) -> Result<RehearseCmd, String> {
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

fn format_named(word: &str) -> Result<Format, String> {
    Ok(match word {
        "json" => Format::Json,
        "toml" => Format::Toml,
        "ron" => Format::Ron,
        "csv" => Format::Csv,
        "markdown" | "md" => Format::Markdown,
        other => return Err(format!("unknown format {other}")),
    })
}

/// Read the `logs` options.
pub fn logs_query(words: &[String]) -> Result<LogsQuery, String> {
    let (flags, _) = split_flags(words, &["follow", "json"])?;
    let tail = match flag(&flags, "tail") {
        Some(n) => n.parse().map_err(|_| format!("--tail {n}: not a number"))?,
        None => 50,
    };
    let level = flag(&flags, "level").map(str::to_owned);
    if let Some(l) = level
        .as_deref()
        .filter(|l| !matches!(*l, "info" | "warn" | "error"))
    {
        return Err(format!("unknown level {l} (info, warn, error)"));
    }
    let follow = flag(&flags, "follow").is_some();
    Ok(LogsQuery {
        tail,
        follow,
        level,
    })
}

fn two_words(words: &[String]) -> Result<Command, String> {
    let rest = &words[1..];
    let arg = |i: usize, what: &str| rest.get(i).cloned().ok_or(format!("missing {what}"));
    Ok(match words[0].as_str() {
        "nav" | "go" => match arg(0, "screen")?.as_str() {
            "back" => Command::Back,
            "forward" => Command::Forward,
            s => Command::Nav(screen_by_name(s).ok_or(format!("unknown screen {s}"))?),
        },
        "vault" => match (arg(0, "open or close")?.as_str(), rest.get(1)) {
            ("open", Some(path)) => Command::VaultOpen(path.clone()),
            ("close", _) => Command::VaultClose,
            _ => return Err("vault open <folder> | vault close".into()),
        },
        "item" => Command::Item(item(rest)?),
        "stack" => Command::Stack(stack(rest)?),
        "homework" => Command::Homework(homework::parse(rest)?),
        "appearance" => Command::Appearance(appearance::parse(rest)?),
        "pdf" => pdf::parse(rest)?,
        "rehearse" => Command::Rehearse(rehearse(rest)?),
        "screenshot" => Command::Screenshot(arg(0, "PNG path")?.into()),
        "logs" => Command::Logs(logs_query(rest)?),
        "log" => Command::Log(crate::control_log::parse(rest)?),
        "subscribe" | "events" => Command::Subscribe(rest.to_vec()),
        "export" => {
            let (flags, pos) = split_flags(rest, &["scheduling"])?;
            Command::Export(ExportArgs {
                format: format_named(need(&pos, 0, "format")?)?,
                dest: need(&pos, 1, "destination folder")?.to_owned(),
                stack: flag(&flags, "stack").map(str::to_owned),
                scheduling: flag(&flags, "scheduling").is_some(),
            })
        }
        "import" => {
            let (flags, pos) = split_flags(rest, &["root"])?;
            let path = need(&pos, 0, "file to import")?.to_owned();
            let stack = flag(&flags, "stack").map(str::to_owned);
            let new_stack = flag(&flags, "new-stack").map(str::to_owned);
            let root = flags.iter().any(|(n, _)| *n == "root");
            if [stack.is_some(), new_stack.is_some(), root]
                .iter()
                .filter(|b| **b)
                .count()
                > 1
            {
                return Err(
                    "choose one destination: --root, --new-stack NAME or --stack F".to_owned(),
                );
            }
            Command::Import {
                path,
                stack,
                root,
                new_stack,
            }
        }
        other => return Err(format!("unknown command {other} (try help)")),
    })
}

/// The command `words` stand for.
pub fn command_from_words(words: &[String]) -> Result<Command, String> {
    let first = words.first().map(String::as_str).ok_or("empty command")?;
    Ok(match first {
        "state" => Command::State,
        "help" | "commands" => help::parse(&words[1..])?,
        "calendar" => calendar::parse(&words[1..])?,
        "reminders" => calendar::reminders(&words[1..])?,
        "board" => board::parse(&words[1..])?,
        "diary" => diary::parse(&words[1..])?,
        "reports" | "report" => reports::parse(&words[1..])?,
        "ui" => ui::parse(&words[1..])?,
        "achievements" | "graph" | "assistant" | "agent" | "settings" | "match" | "folders" => {
            panels::parse(words)?
        }
        "audit" => Command::Audit,
        "ollama" => ollama::parse(&words[1..])?,
        "wizard" => wizard::parse(&words[1..])?,
        "back" => Command::Back,
        "forward" => Command::Forward,
        "notices" | "notifications" => Command::Notices,
        "dismiss" => Command::Dismiss,
        "close" => Command::CloseModal,
        "settle" | "wait" => Command::Settle,
        _ => return two_words(words),
    })
}
