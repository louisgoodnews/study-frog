//! Adding, listing and renaming PDFs from the library. Pure; works on the state in place.

use crate::effect::Effect;
use crate::pdf_library_types::{LibraryJob, LibraryMsg};
use crate::pdf_types::PdfEffect;
use crate::state::{Notice, NoticeKind, State};

/// The effect that lists the PDFs.
pub fn load() -> Effect {
    Effect::Pdf(PdfEffect::Library(LibraryJob::Load))
}

/// Shows a notice of the given kind with the text.
fn say(state: &mut State, kind: NoticeKind, text: String) {
    state.notice = Some(Notice { kind, text });
}

/// Returns the pending rename as an id and new name, or nothing when the new name is blank.
fn rename_to(state: &State) -> Option<(String, String)> {
    state
        .pdf_library
        .rename
        .clone()
        .filter(|(_, n)| !n.trim().is_empty())
}

/// Starts renaming the file at `path`, with its file name as the text to edit.
fn start_rename(state: &mut State, path: String) {
    let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
    state.pdf_library.rename = Some((path, name));
}

/// Shows the new path and how many files that mentioned it were updated, then ends the rename.
fn renamed(state: &mut State, path: String, n: usize) -> Vec<Effect> {
    say(
        state,
        NoticeKind::Info,
        format!("Renamed to {path}; {n} files that mentioned it were updated."),
    );
    state.pdf_library.rename = None;
    state.pdf = state
        .pdf
        .take()
        .filter(|v| !v.path.is_empty() && v.path != path);
    vec![load()]
}

/// Applies one library message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: LibraryMsg) -> Vec<Effect> {
    match msg {
        LibraryMsg::Load => vec![load()],
        LibraryMsg::Loaded(Ok(rows)) => {
            state.pdf_library.rows = rows;
            Vec::new()
        }
        LibraryMsg::Loaded(Err(e)) => {
            say(
                state,
                NoticeKind::Error,
                format!("Could not list the PDFs: {e}"),
            );
            Vec::new()
        }
        LibraryMsg::AddTo(folder) if folder.is_empty() => {
            say(
                state,
                NoticeKind::Error,
                "Open a stack first, then add the PDF to it.".to_owned(),
            );
            Vec::new()
        }
        LibraryMsg::AddTo(folder) => {
            vec![Effect::Pdf(PdfEffect::Library(LibraryJob::Add { folder }))]
        }
        LibraryMsg::Added(Ok(Some(path))) => {
            say(
                state,
                NoticeKind::Info,
                format!("Added {path}. It is indexed in a moment."),
            );
            vec![load()]
        }
        LibraryMsg::Added(Ok(None)) => Vec::new(),
        LibraryMsg::Added(Err(e)) => {
            say(
                state,
                NoticeKind::Error,
                format!("Could not add the PDF: {e}"),
            );
            Vec::new()
        }
        LibraryMsg::StartRename(path) => {
            start_rename(state, path);
            Vec::new()
        }
        LibraryMsg::RenameEdit(name) => {
            state.pdf_library.rename = state.pdf_library.rename.take().map(|(p, _)| (p, name));
            Vec::new()
        }
        LibraryMsg::CancelRename => {
            state.pdf_library.rename = None;
            Vec::new()
        }
        LibraryMsg::DoRename => match rename_to(state) {
            Some((path, name)) => vec![Effect::Pdf(PdfEffect::Library(LibraryJob::Rename {
                path,
                name: name.trim().to_owned(),
            }))],
            None => Vec::new(),
        },
        LibraryMsg::Renamed(Ok((path, n))) => renamed(state, path, n),
        LibraryMsg::Renamed(Err(e)) => {
            say(state, NoticeKind::Error, format!("Could not rename: {e}"));
            Vec::new()
        }
    }
}
