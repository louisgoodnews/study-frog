use super::*;
use crate::model::ui_language::{label, label_args};

/// The preview section when a file or folder is analyzed.
pub fn preview(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    let lang = &state.lang;
    let Some(p) = &t.preview else { return };
    let (create, dup, err) = p.counts;

    ui.add_space(6.0);
    ui.separator();
    ui.add_space(4.0);

    let total_s = p.total.to_string();
    ui.strong(label_args(
        lang,
        "ui-modals-preview-found",
        &[("adapter", &p.adapter), ("total", &total_s)],
    ));
    let (c_s, d_s, e_s, st_s, fl_s) = (
        create.to_string(),
        dup.to_string(),
        err.to_string(),
        p.new_stacks.to_string(),
        p.files.to_string(),
    );
    ui.label(label_args(
        lang,
        "ui-modals-preview-counts",
        &[
            ("create", &c_s),
            ("dup", &d_s),
            ("err", &e_s),
            ("stacks", &st_s),
            ("files", &fl_s),
        ],
    ));

    if create > 0 || dup > 0 || err > 0 {
        ui.add_space(2.0);
        let pal = palette_of(ui);
        ui.horizontal_wrapped(|ui| {
            if create > 0 {
                kit::pill(
                    ui,
                    &label_args(lang, "ui-modals-preview-new-pill", &[("count", &c_s)]),
                    pal.success,
                );
            }
            if dup > 0 {
                kit::pill(
                    ui,
                    &label_args(lang, "ui-modals-preview-dup-pill", &[("count", &d_s)]),
                    pal.warning,
                );
            }
            if err > 0 {
                kit::pill(
                    ui,
                    &label_args(lang, "ui-modals-preview-err-pill", &[("count", &e_s)]),
                    pal.danger,
                );
            }
            if p.new_stacks > 0 {
                kit::pill(
                    ui,
                    &label_args(lang, "ui-modals-preview-stacks-pill", &[("count", &st_s)]),
                    pal.warning,
                );
            }
        });
        if p.new_stacks > 0 && t.scope.is_some() && p.csv.is_some() {
            let target = t.scope.as_deref().unwrap_or_default();
            ui.add_space(2.0);
            if ui
                .button(label_args(
                    lang,
                    "ui-modals-preview-flatten",
                    &[("target", target)],
                ))
                .on_hover_text(label(lang, "ui-modals-preview-flatten-hint"))
                .clicked()
            {
                send(
                    out,
                    TransferMsg::Csv(crate::transfer_csv::CsvChange::Column(
                        crate::transfer_csv::Role::Stack,
                        None,
                    )),
                );
            }
        }
    }

    for w in &p.warnings {
        ui.weak(w);
    }

    ui.add_space(4.0);
    let preview_height = (ui.ctx().content_rect().height() - 600.0).clamp(60.0, 140.0);
    egui::ScrollArea::vertical()
        .id_salt("preview-items-scroll")
        .max_height(preview_height)
        .show(ui, |ui| {
            for l in &p.lines {
                line_item(lang, ui, &l.title, &l.folder, &l.verdict);
            }
        });

    if dup > 0 {
        duplicate_policy(state, ui, out);
    }

    if let Some(info) = &p.csv {
        ui.add_space(4.0);
        super::super::modal_csv::settings(info, state.prompt_run.reply.is_some(), lang, ui, out);
    }

    if p.scheduling {
        ui.add_space(2.0);
        let mut on = t.with_schedule;
        if ui
            .checkbox(&mut on, label(lang, "ui-modals-preview-with-schedule"))
            .changed()
        {
            send(out, TransferMsg::WithSchedule(on));
        }
    }

    ui.add_space(6.0);

    let can_import = !t.busy && create + dup > 0;
    let import_btn = egui::Button::new(
        RichText::new(label(lang, "ui-modals-transfer-import-tab"))
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Body))
            .color(palette_of(ui).on_accent),
    )
    .fill(palette_of(ui).accent)
    .min_size(vec2(130.0, 32.0));

    if ui
        .add_enabled(can_import, import_btn)
        .on_hover_text(label(lang, "ui-modals-preview-import-hint"))
        .clicked()
    {
        send(out, TransferMsg::Import);
    }
}
