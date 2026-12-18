use super::*;

/// Pushes a transfer message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: TransferMsg) {
    out.push(Msg::Library(crate::library_ui::LibraryMsg::Transfer(m)));
}

/// Returns the text that describes the verdict of an import line.
pub(in super::super) fn verdict_text(v: &Verdict) -> String {
    match v {
        Verdict::Create => "new".to_owned(),
        Verdict::Duplicate(p) => format!("exists at {p}"),
        Verdict::Error(e) => format!("error: {e}"),
    }
}

/// Draws the coloured badge of an import line's verdict.
pub(in super::super) fn verdict_badge(ui: &mut egui::Ui, v: &Verdict) {
    let p = palette_of(ui);
    let (text, color) = match v {
        Verdict::Create => ("new", p.success),
        Verdict::Duplicate(_) => ("exists", p.warning),
        Verdict::Error(_) => ("error", p.danger),
    };
    kit::pill(ui, text, color);
}

/// Draws one import line with its title, its folder and its verdict.
pub(in super::super) fn line_item(ui: &mut egui::Ui, title: &str, folder: &str, v: &Verdict) {
    ui.horizontal(|ui| {
        verdict_badge(ui, v);
        ui.add_space(2.0);
        ui.label(RichText::new(title).strong());
        ui.weak(format!("in {folder} ({})", verdict_text(v)));
    });
}

/// Draws the choice of how to handle duplicate items during the transfer.
pub(in super::super) fn duplicate_policy(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Items that exist:").strong());
        for (pol, label) in [
            (Policy::Skip, "Skip"),
            (Policy::Replace, "Replace"),
            (Policy::KeepBoth, "Keep both"),
        ] {
            if ui.selectable_label(t.policy == pol, label).clicked() {
                send(out, TransferMsg::Policy(pol));
            }
        }
    });
}
