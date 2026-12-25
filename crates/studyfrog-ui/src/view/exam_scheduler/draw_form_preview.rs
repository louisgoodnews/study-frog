use super::*;
use crate::model::ui_language::LangState;
use crate::theme::Palette;
use crate::view::games::{lang_text as lt, lang_text_args as lta};

/// Draws the schedule preview blocks and warnings when available.
pub(super) fn draw_preview(lang: &LangState, f: &ExamSchedForm, p: &Palette, ui: &mut egui::Ui) {
    let Some(preview) = &f.preview else {
        return;
    };
    ui.add_space(6.0);
    ui.label(RichText::new(lt(lang, "games-sched-preview-title")).strong());
    if preview.blocks.is_empty() {
        ui.weak(lt(lang, "games-sched-no-blocks"));
    } else {
        let days = preview.blocks.len().to_string();
        let slots: String = preview
            .blocks
            .iter()
            .map(|b| b.item_uids.len())
            .sum::<usize>()
            .to_string();
        ui.label(lta(
            lang,
            "games-sched-preview-totals",
            &[("days", &days), ("slots", &slots)],
        ));
        for block in preview.blocks.iter().take(5) {
            let date = format_date(block.date);
            let items = block.item_uids.len().to_string();
            let new_c = block.new_count.to_string();
            let rev_c = block.review_count.to_string();
            let line = lta(
                lang,
                "games-sched-block-line",
                &[
                    ("date", &date),
                    ("items", &items),
                    ("new", &new_c),
                    ("review", &rev_c),
                ],
            );
            ui.label(RichText::new(format!("  {line}")).color(p.text_weak));
        }
    }
    for warn in &preview.warnings {
        ui.colored_label(p.warning, warn);
    }
}

/// Draws the Apply, Preview, and Cancel buttons of the exam scheduler form.
pub(super) fn draw_actions(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if kit::primary_button(ui, &lt(lang, "games-sched-apply"))
            .on_hover_text(lt(lang, "games-sched-apply-hint"))
            .clicked()
        {
            send(out, ExamSchedMsg::Apply);
        }
        if ui
            .button(lt(lang, "games-sched-preview-btn"))
            .on_hover_text(lt(lang, "games-sched-preview-hint"))
            .clicked()
        {
            send(out, ExamSchedMsg::RefreshPreview);
        }
        if ui
            .button(lt(lang, "common-cancel"))
            .on_hover_text(lt(lang, "games-sched-cancel-hint"))
            .clicked()
        {
            send(out, ExamSchedMsg::Close);
        }
    });
}
