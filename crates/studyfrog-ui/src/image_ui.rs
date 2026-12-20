//! Adding a picture to a text area: choose the file, copy it into the vault, put the Markdown for it at
//! the end of the text. Pure.
use crate::effect::EffectImport;

use studyfrog_service::image_edit::Turn;

use crate::effect::Effect;
use crate::images::{append_line, image_markdown};
use crate::modal::{CreateForm, Field, Modal};
use crate::state::{Notice, NoticeKind, State};

/// The text area a picture is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageTarget {
    /// A text area of the open item, by index.
    Item(usize),
    /// A text area of the Create dialog.
    Create(Field),
}

/// What a finished "add a picture" gives back: its vault path, or nothing when the user cancelled.
pub type Added = Result<Option<String>, String>;

/// The user asked to add a picture.
pub fn pick(target: ImageTarget) -> Vec<Effect> {
    vec![Effect::Import(EffectImport::AddImage(target))]
}

/// Appends the image markdown for the relative path to the given text.
fn insert_into(text: &str, rel: &str) -> String {
    append_line(text, &image_markdown(rel))
}

/// Inserts an image into the answer or text field of the create form, leaving the other fields unchanged.
fn into_create(form: CreateForm, field: Field, rel: &str) -> CreateForm {
    match field {
        Field::Text => CreateForm {
            text: insert_into(&form.text, rel),
            ..form
        },
        Field::Answer => CreateForm {
            answer: insert_into(&form.answer, rel),
            ..form
        },
        _ => form,
    }
}

/// The picture was copied (or the user cancelled, or it failed).
pub fn added(state: &mut State, target: ImageTarget, result: Added) -> Vec<Effect> {
    let rel = match result {
        Ok(Some(rel)) => rel,
        Ok(None) => return Vec::new(),
        Err(e) => {
            let notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not add the picture: {e}"),
            });
            state.notice = notice;
            return Vec::new();
        }
    };
    match target {
        ImageTarget::Item(i) => {
            if let Some(f) = state.editor.as_mut().and_then(|e| e.form.fields.get_mut(i)) {
                f.text = insert_into(&f.text, &rel);
            }
        }
        ImageTarget::Create(field) => {
            if let Some(Modal::Create(form)) = state.modal.take() {
                state.modal = Some(Modal::Create(into_create(form, field, &rel)));
            }
        }
    }
    Vec::new()
}

/// The user asked for a rotated copy of a vault picture; the copy is made by the effect.
pub fn rotate_copy(path: String, turn: Turn) -> Vec<Effect> {
    vec![Effect::Import(EffectImport::EditPicture(path, turn))]
}

/// The rotated copy was made (or it failed). Both outcomes go to the notice line; the notice holds the
/// new vault path or the error text. Wording the notice needs the catalogue, which this layer does not have.
pub fn rotated(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    state.notice = Some(match result {
        Ok(rel) => Notice {
            kind: NoticeKind::Info,
            text: rel,
        },
        Err(e) => Notice {
            kind: NoticeKind::Error,
            text: e,
        },
    });
    Vec::new()
}
