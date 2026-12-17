use super::*;

/// [`start_setup`] applied in place.
pub(crate) fn start_setup_in_place(state: &mut State) {
    state.rehearse.form = apply_edit(
        state.rehearse.form.clone(),
        SetupEdit::Preset(Preset::Spaced),
    );
}
