//! Writing prompt files. Thin: the texts are the service's.

use std::fs;
use std::path::Path;

use studyfrog_core::prompt_graph::PromptGraph;
use studyfrog_service::prompt_store::{list_prompts, open_prompt, rename_prompt, save_prompt};
use studyfrog_service::prompts::{PROMPTS, clip, file_name, file_text, prompt_with};
use studyfrog_service::session::{ServiceError, describe_service_error};

use crate::exec::Worker;
use crate::model::ui_language::with_english;
use crate::msg::Msg;
use crate::prompt_file::{FileEffect, FileFault, FileMsg};
use crate::prompt_run::{Attachment, PromptRunMsg};
use crate::prompts_ui::{PromptsEffect, PromptsMsg, pick_refs};
use crate::view::help::tr_args;
use crate::view::image::with_catalogue;

/// Formats a pluralized catalogue message from the active frame catalogue or English fallback.
fn tr_count_args(key: &str, count_name: &str, count: usize, pairs: &[(&str, &str)]) -> String {
    with_catalogue(|c| studyfrog_i18n::t_count_args(c, key, count_name, count, pairs))
        .or_else(|| {
            with_english(|c| studyfrog_i18n::t_count_args(c, key, count_name, count, pairs))
        })
        .unwrap_or_else(|| key.to_owned())
}

/// Writes the chosen prompts into a folder the user picks, and returns a summary of how many were saved, or none when cancelled.
fn write(w: &Worker, ids: &[&str], picks: &[(String, usize)]) -> Result<Option<String>, String> {
    let Some(folder) = w.folder_picker.and_then(|pick| pick()) else {
        return Ok(None);
    };
    let mut written = 0;
    for source in PROMPTS.iter().filter(|s| ids.contains(&s.id)) {
        let prompt = prompt_with(source, &pick_refs(picks));
        let target = folder.join(file_name(&prompt));
        fs::write(&target, file_text(&prompt)).map_err(|e| format!("{}: {e}", target.display()))?;
        written += 1;
    }
    let folder_str = folder.display().to_string();
    Ok(Some(tr_count_args(
        "ui-misc-prompts-exported",
        "n",
        written,
        &[("folder", &folder_str)],
    )))
}

/// The kinds of file offered for attaching: text, source and data files.
const EXTENSIONS: [&str; 17] = [
    "txt", "md", "py", "r", "rs", "php", "java", "toml", "html", "xml", "json", "csv", "tsv",
    "cpp", "c", "h", "hpp",
];

/// Reads a prompt graph from its TOML file (EPIC-095 slice 5).
fn read_graph(path: &str) -> Result<PromptGraph, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    studyfrog_config::prompt_graph::parse_prompt_graph(&text).map_err(|e| e.to_string())
}

/// Read a text file for the assistant, cut to the limit. Nothing leaves this computer here.
fn read_attachment(path: &str) -> Result<Attachment, String> {
    let name = Path::new(path)
        .file_name()
        .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned());
    let bytes = fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    if bytes.contains(&0) {
        return Err(tr_args("ui-misc-prompts-not-text", &[("name", &name)]));
    }
    let (text, cut) = clip(&String::from_utf8_lossy(&bytes));
    if text.trim().is_empty() {
        return Err(tr_args("ui-misc-prompts-file-empty", &[("name", &name)]));
    }
    Ok((name, text, cut))
}

/// The CSV of an answer, written where the import dialog can read it.
fn write_reply(csv: &str) -> Result<String, String> {
    let target =
        std::env::temp_dir().join(format!("studyfrog-ai-answer-{}.csv", std::process::id()));
    fs::write(&target, csv).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(target.display().to_string())
}

/// Wraps a prompt run message as a prompts message.
fn run_msg(m: PromptRunMsg) -> Msg {
    Msg::Prompts(PromptsMsg::Run(m))
}

/// Perform one job and report.
pub fn run(w: &Worker, effect: PromptsEffect) -> Msg {
    match effect {
        PromptsEffect::Export(ids, picks) => {
            Msg::Prompts(PromptsMsg::Saved(write(w, &ids, &picks)))
        }
        PromptsEffect::Browse => {
            let picked = w.file_picker.and_then(|pick| pick(&EXTENSIONS));
            run_msg(PromptRunMsg::Browsed(
                picked.map(|p| p.display().to_string()),
            ))
        }
        PromptsEffect::Read(path) => run_msg(PromptRunMsg::Read(read_attachment(&path))),
        PromptsEffect::WriteReply(csv) => run_msg(PromptRunMsg::Written(write_reply(&csv))),
        PromptsEffect::ReadGraph(path) => run_msg(PromptRunMsg::GraphLoaded(read_graph(&path))),
    }
}

/// Runs one job in the prompts folder. A service failure keeps its kind, and the name it was about for a taken name.
fn in_dir<T>(
    name: &str,
    job: impl FnOnce(&Path) -> Result<T, ServiceError>,
) -> Result<T, FileFault> {
    let dir = crate::runtime::paths()
        .map(|p| p.prompts)
        .ok_or(FileFault::NoHome)?;
    job(dir.as_path()).map_err(|e| fault(&e, name))
}

/// The kind of a service failure, as the Builder shows it.
fn fault(e: &ServiceError, name: &str) -> FileFault {
    match e {
        ServiceError::Conflict(_) => FileFault::Taken(name.to_owned()),
        ServiceError::Invalid(why) => FileFault::Invalid(why.clone()),
        other => FileFault::Io(describe_service_error(other)),
    }
}

/// Does one saved-prompt job of the Builder and reports the result to it (EPIC-095 slice 7).
pub fn run_file(effect: FileEffect) -> Msg {
    Msg::PromptFile(match effect {
        FileEffect::List => FileMsg::Listed(in_dir("", list_prompts)),
        FileEffect::Save(graph) => {
            let name = graph.name.clone();
            FileMsg::Saved(in_dir(&name, |dir| {
                save_prompt(dir, &graph).map(|_| graph.clone())
            }))
        }
        FileEffect::Open(name) => {
            FileMsg::Opened(name.clone(), in_dir(&name, |dir| open_prompt(dir, &name)))
        }
        FileEffect::Rename(old, new) => FileMsg::Renamed(in_dir(&new, |dir| {
            rename_prompt(dir, &old, &new).map(|_| new.clone())
        })),
    })
}
