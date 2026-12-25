//! The Canvas screen's effects (STORY-0256): read a stack's `_canvas.toml`, or save its layout as an edit. The write is
//! atomic (the service's `write_new`), a file that does not parse is never written over, and each saved edit keeps an
//! undo entry with the previous text. Parsing lives here because the service must not depend on `studyfrog-graph`.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use studyfrog_graph::canvas::{CanvasDoc, parse_canvas_toml, serialize_canvas_toml};
use studyfrog_md::ulid::{compose_ulid, format_ulid};
use studyfrog_service::create::{fresh_id_source, write_new};
use studyfrog_service::folder_ops_types::{FolderSnapshot, UndoAction};
use studyfrog_service::mcp_undo::{UndoEntry, record_undo};
use studyfrog_service::session::ServiceError;

use crate::canvas_types::{CanvasEffect, CanvasMsg};
use crate::exec::Worker;
use crate::msg::Msg;
use crate::view::help::{tr, tr_args};

/// The file name of a stack's canvas, inside the stack's folder.
pub const CANVAS_FILE: &str = "_canvas.toml";

/// Where the canvas of the stack folder `stack` is stored in the vault at `root`.
pub fn canvas_path(root: &Path, stack: &str) -> PathBuf {
    root.join(stack).join(CANVAS_FILE)
}

/// Read a stack's canvas. `Ok(None)` when the stack has none yet; an unparseable file is an error that names the
/// file, and it is left as it is.
pub fn load_canvas(root: &Path, stack: &str) -> Result<Option<CanvasDoc>, ServiceError> {
    let path = canvas_path(root, stack);
    match fs::read_to_string(&path) {
        Ok(text) => parse(&path, &text).map(Some),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(ServiceError::Io(format!("{}: {e}", path.display()))),
    }
}

/// Parses the canvas file text, turning a parse failure into an error that says the file was left unchanged.
fn parse(path: &Path, text: &str) -> Result<CanvasDoc, ServiceError> {
    parse_canvas_toml(text).map_err(|e| {
        let (p, err) = (path.display().to_string(), e.to_string());
        ServiceError::Invalid(tr_args(
            "ui-editor-canvas-parse-failed",
            &[("path", &p), ("error", &err)],
        ))
    })
}

/// Write the canvas of `stack` as an edit: atomically, and only over a file that parses (or no file). `label`
/// names the change for the undo list; `now_ms` is the time of the change.
pub fn save_canvas(
    root: &Path,
    stack: &str,
    doc: &CanvasDoc,
    label: &str,
    now_ms: u64,
) -> Result<(), ServiceError> {
    let path = canvas_path(root, stack);
    let prior = read_prior(&path)?;
    let text = serialize_canvas_toml(doc).map_err(|e| ServiceError::Invalid(e.to_string()))?;
    write_new(&path, &text)?;
    let rel = Path::new(stack)
        .join(CANVAS_FILE)
        .to_string_lossy()
        .into_owned();
    let snapshot = match prior {
        Some(old) => FolderSnapshot(vec![UndoAction::WriteFile(rel, old)]),
        None => FolderSnapshot(vec![UndoAction::DeleteFile(rel)]),
    };
    keep_undo(root, label, now_ms, snapshot)
}

/// The text the file holds before an edit, or `None` when there is no file. A file that exists but cannot be read
/// or parsed stops the save, so that nothing is overwritten.
fn read_prior(path: &Path) -> Result<Option<String>, ServiceError> {
    match fs::read_to_string(path) {
        Ok(text) => parse(path, &text).map(|_| Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(ServiceError::Io(format!("{}: {e}", path.display()))),
    }
}

/// Records an undo entry holding the folder snapshot, with a fresh id and the current time.
fn keep_undo(
    root: &Path,
    label: &str,
    now_ms: u64,
    snapshot: FolderSnapshot,
) -> Result<(), ServiceError> {
    let ids = fresh_id_source(now_ms)?;
    let entry = UndoEntry {
        id: format_ulid(compose_ulid(ids.now_ms, ids.random)),
        label: label.to_owned(),
        at_ms: i64::try_from(now_ms).unwrap_or(i64::MAX),
        snapshot,
    };
    record_undo(root, &entry)
}

/// Perform one canvas effect and report the result as a message. Nothing happens with no vault open.
pub fn run(w: &mut Worker, effect: CanvasEffect, now_ns: i64) -> Vec<Msg> {
    let Some(root) = w.session.as_ref().map(|s| s.root.clone()) else {
        return Vec::new();
    };
    match effect {
        CanvasEffect::Open { preferred, stacks } => open(&root, preferred, &stacks),
        CanvasEffect::Save { stack, doc } => {
            let now_ms = u64::try_from(now_ns / 1_000_000).unwrap_or(0);
            let result =
                save_canvas(&root, &stack, &doc, &label(&stack), now_ms).map_err(|e| e.to_string());
            vec![Msg::Canvas(CanvasMsg::Saved { stack, result })]
        }
    }
}

/// Returns the undo label for a canvas change, naming the stack when there is one.
fn label(stack: &str) -> String {
    if stack.is_empty() {
        tr("ui-editor-canvas-undo-plain")
    } else {
        tr_args("ui-editor-canvas-undo-stack", &[("stack", stack)])
    }
}

/// Chooses the stack to show and loads its canvas, returning the loaded message.
fn open(root: &Path, preferred: Option<String>, stacks: &[String]) -> Vec<Msg> {
    let Some(stack) = choose(root, preferred, stacks) else {
        return Vec::new();
    };
    let result = load_canvas(root, &stack).map_err(|e| e.to_string());
    vec![Msg::Canvas(CanvasMsg::Loaded { stack, result })]
}

/// The stack to open: the one used last if it still exists, else the first with a canvas, else the first stack.
fn choose(root: &Path, preferred: Option<String>, stacks: &[String]) -> Option<String> {
    preferred
        .filter(|p| stacks.contains(p))
        .or_else(|| {
            stacks
                .iter()
                .find(|s| canvas_path(root, s).is_file())
                .cloned()
        })
        .or_else(|| stacks.first().cloned())
}
