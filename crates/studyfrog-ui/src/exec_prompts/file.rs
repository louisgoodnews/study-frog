//! Worker execution of saved-prompt file jobs for the Builder (EPIC-095 slice 7).

use std::path::Path;

use studyfrog_service::prompt_export::export_prompt;
use studyfrog_service::prompt_store::{
    delete_prompt, list_prompts, open_prompt, rename_prompt, save_prompt,
};
use studyfrog_service::session::{ServiceError, describe_service_error};

use crate::exec::Worker;
use crate::msg::Msg;
use crate::prompt_file::{FileEffect, FileFault, FileMsg};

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
pub fn run_file(w: &Worker, effect: FileEffect) -> Msg {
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
        FileEffect::Delete(name) => FileMsg::Deleted(in_dir(&name, |dir| {
            delete_prompt(dir, &name).map(|()| name.clone())
        })),
        FileEffect::Export(graph) => {
            let Some(folder) = w.folder_picker.and_then(|pick| pick()) else {
                return Msg::PromptFile(FileMsg::Exported(Ok(None)));
            };
            let name = graph.name.clone();
            let result = export_prompt(&folder, &graph, None, |_| Some(0))
                .map(|_| Some(name.clone()))
                .map_err(|e| fault(&e, &name));
            FileMsg::Exported(result)
        }
    })
}
