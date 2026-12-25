use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Pushes a transfer message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: TransferMsg) {
    out.push(Msg::Library(crate::library_ui::LibraryMsg::Transfer(m)));
}

/// Returns the text that describes the verdict of an import line.
pub(in super::super) fn verdict_text(lang: &LangState, v: &Verdict) -> String {
    match v {
        Verdict::Create => label(lang, "ui-modals-verdict-new").into_owned(),
        Verdict::Duplicate(p) => label_args(lang, "ui-modals-verdict-exists-at", &[("path", p)]),
        Verdict::Error(e) => label_args(lang, "ui-modals-verdict-error-detail", &[("error", e)]),
    }
}

/// Draws the coloured badge of an import line's verdict.
pub(in super::super) fn verdict_badge(lang: &LangState, ui: &mut egui::Ui, v: &Verdict) {
    let p = palette_of(ui);
    let (key, color) = match v {
        Verdict::Create => ("ui-modals-verdict-new", p.success),
        Verdict::Duplicate(_) => ("ui-modals-verdict-exists", p.warning),
        Verdict::Error(_) => ("ui-modals-verdict-error", p.danger),
    };
    kit::pill(ui, &label(lang, key), color);
}

/// Draws one import line with its title, its folder and its verdict.
pub(in super::super) fn line_item(
    lang: &LangState,
    ui: &mut egui::Ui,
    title: &str,
    folder: &str,
    v: &Verdict,
) {
    ui.horizontal(|ui| {
        verdict_badge(lang, ui, v);
        ui.add_space(2.0);
        ui.label(RichText::new(title).strong());
        let verdict = verdict_text(lang, v);
        ui.weak(label_args(
            lang,
            "ui-modals-preview-in-folder",
            &[("folder", folder), ("verdict", &verdict)],
        ));
    });
}

/// Draws the choice of how to handle duplicate items during the transfer.
pub(in super::super) fn duplicate_policy(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    let lang = &state.lang;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(label(lang, "ui-modals-preview-dup-label")).strong());
        for (pol, key) in [
            (Policy::Skip, "ui-modals-policy-skip"),
            (Policy::Replace, "ui-modals-policy-replace"),
            (Policy::KeepBoth, "ui-modals-policy-keep-both"),
        ] {
            if ui
                .selectable_label(t.policy == pol, label(lang, key))
                .clicked()
            {
                send(out, TransferMsg::Policy(pol));
            }
        }
    });
}
