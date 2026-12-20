//! Words to commands: `nav home`, `item create card "Title" --text q --answer a`, `rehearse rate good`.

use crate::control_cmd::{Command, ExportArgs};
use crate::control_words_items::{flag, item, need, split_flags, stack};

pub mod appearance;
pub mod board;
pub mod calendar;
pub mod diary;
pub mod help;
pub mod homework;
mod logs;
pub mod ollama;
pub mod panels;
pub mod pdf;
mod rehearsal;
pub mod reports;
mod screens;
pub mod trash;
pub mod ui;
pub mod wizard;
use crate::transfer_types::Format;
pub use logs::logs_query;
use rehearsal::rehearse;
pub use screens::screen_by_name;

/// The export format a word names: json, toml, ron, csv or markdown.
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

/// The command for the words after a two-word command such as `nav`, `vault` or `export`.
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
        "trash" => Command::Trash(trash::parse(rest)?),
        "appearance" if rest.first().map(String::as_str) == Some("language") => {
            Command::Language(appearance::language(&rest[1..])?)
        }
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
            let (flags, pos) = split_flags(rest, &["root", "preview"])?;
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
            let preview = flags.iter().any(|(n, _)| *n == "preview");
            Command::Import {
                path,
                stack,
                root,
                new_stack,
                preview,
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
