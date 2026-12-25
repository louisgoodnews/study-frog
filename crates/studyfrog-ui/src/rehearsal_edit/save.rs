//! Saves the card being edited to its document, then reports the result.

use super::RehearsalEditEffect;
use crate::effect::Effect;
use crate::modal::Modal;
use crate::model::ui_language::label;
use crate::rehearsal_edit_doc::apply_to_doc;
use crate::state::State;

/// Saves the card being edited: checks the title, then writes the document.
pub(super) fn save_edit(state: &mut State) -> Vec<Effect> {
    let lang = &state.lang;
    let Some(Modal::EditItem(m)) = state.modal.as_mut() else {
        return Vec::new();
    };
    if m.busy {
        return Vec::new();
    }
    if m.title.trim().is_empty() {
        m.error = Some(label(lang, "ui-modals-edit-empty-title").into_owned());
        return Vec::new();
    }
    m.busy = true;
    m.error = None;
    let doc = apply_to_doc(m);
    vec![Effect::RehearsalEdit(RehearsalEditEffect::Save(
        m.uid,
        m.path.clone(),
        Box::new(doc),
        m.hash,
    ))]
}
