//! The texts of the Builder's toolbar notices (EPIC-095 slice 7): each notice, refusal and failure, from the catalogue.
//! A service failure is named by its kind; its reason, when it has one, is the service's text.

use crate::model::ui_language::{LangState, label, label_args};
use crate::prompt_file::{FileFault, FileNotice, Refusal};

/// The catalogue text of a notice of the Builder's saved prompts.
pub fn notice_text(lang: &LangState, notice: &FileNotice) -> String {
    match notice {
        FileNotice::Saved(name) => label_args(lang, "prompt-file-saved", &[("name", name.as_str())]),
        FileNotice::Opened(name) => label_args(lang, "prompt-file-opened", &[("name", name.as_str())]),
        FileNotice::Renamed(name) => label_args(lang, "prompt-file-renamed", &[("name", name.as_str())]),
        FileNotice::Deleted(name) => label_args(lang, "prompt-file-deleted", &[("name", name.as_str())]),
        FileNotice::Exported(name) => label_args(lang, "prompt-file-exported", &[("name", name.as_str())]),
        FileNotice::ExportCancelled => label(lang, "prompt-file-export-cancelled").into_owned(),
        FileNotice::Refused(why) => refusal_text(lang, why),
        FileNotice::Failed(fault) => fault_text(lang, fault),
    }
}

/// The catalogue text of a step refused before any file was touched.
fn refusal_text(lang: &LangState, why: &Refusal) -> String {
    match why {
        Refusal::NameEmpty => label(lang, "prompt-file-name-empty").into_owned(),
        Refusal::NameNotFile(name) => label_args(lang, "prompt-file-name-not-file", &[("name", name.as_str())]),
        Refusal::NameBuiltin(name) => label_args(lang, "prompt-file-name-builtin", &[("name", name.as_str())]),
        Refusal::NoGraph => label(lang, "prompt-file-no-graph").into_owned(),
        Refusal::NoOpenPrompt => label(lang, "prompt-file-no-open").into_owned(),
        Refusal::RenameUnsaved => label(lang, "prompt-file-rename-unsaved").into_owned(),
        Refusal::Unsaved => label(lang, "prompt-file-unsaved").into_owned(),
    }
}

/// The catalogue text of a step the service failed, by its kind.
fn fault_text(lang: &LangState, fault: &FileFault) -> String {
    match fault {
        FileFault::Taken(name) => label_args(lang, "prompt-file-name-taken", &[("name", name.as_str())]),
        FileFault::Invalid(why) | FileFault::Io(why) => label_args(lang, "prompt-file-failed", &[("why", why.as_str())]),
        FileFault::NoHome => label(lang, "prompt-file-no-home").into_owned(),
    }
}
