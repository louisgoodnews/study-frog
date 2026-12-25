#[path = "draw_form_preview.rs"]
mod preview;

use super::*;
use crate::view::games::{lang_text as lt, lang_text_args as lta};
use preview::{draw_actions, draw_preview};

/// Draw the Exam Scheduler creation/editing panel with target picker, window mode, and live preview.
pub(in super::super) fn draw_form(
    state: &State,
    f: &ExamSchedForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let p = palette_of(ui);
    let lang = &state.lang;
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let heading = lt(
            lang,
            if f.editing.is_some() {
                "games-sched-edit-title"
            } else {
                "games-sched-new-title"
            },
        );
        ui.label(
            RichText::new(heading)
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.add_space(6.0);
        if let Some(t) = text_field(
            ui,
            &lt(lang, "games-sched-title-label"),
            &f.title,
            &lt(lang, "games-sched-title-hint"),
            1,
        ) {
            send(out, ExamSchedMsg::SetTitle(t));
        }
        if let Some(d) = date_field(
            ui,
            &lt(lang, "games-sched-date-label"),
            &f.exam_date,
            today_of(state),
        ) {
            send(out, ExamSchedMsg::SetDate(d));
        }

        ui.add_space(6.0);
        ui.label(RichText::new(lt(lang, "games-sched-window-label")).strong());
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(f.use_proposed, lt(lang, "games-sched-proposed"))
                .on_hover_text(lt(lang, "games-sched-proposed-hint"))
                .clicked()
            {
                send(out, ExamSchedMsg::SetUseProposed(true));
            }
            if ui
                .selectable_label(!f.use_proposed, lt(lang, "games-sched-custom"))
                .on_hover_text(lt(lang, "games-sched-custom-hint"))
                .clicked()
            {
                send(out, ExamSchedMsg::SetUseProposed(false));
            }
        });
        if f.use_proposed {
            if let Some(prop) = &f.proposed {
                let weeks = prop.weeks.to_string();
                kit::pill(
                    ui,
                    &lta(lang, "games-sched-recommended", &[("weeks", &weeks)]),
                    p.accent,
                );
                for reason in &prop.reasons {
                    ui.label(RichText::new(format!("- {reason}")).color(p.text_weak));
                }
            } else {
                ui.weak(lt(lang, "games-sched-attach-hint"));
            }
        } else if let Some(w) = text_field(
            ui,
            &lt(lang, "games-sched-weeks-label"),
            &f.custom_weeks,
            "3",
            1,
        ) {
            send(out, ExamSchedMsg::SetCustomWeeks(w));
        }

        ui.add_space(6.0);
        ui.label(RichText::new(lt(lang, "games-sched-material-label")).strong());
        if let Some(vault) = &state.vault {
            let stack_hint = lt(lang, "games-sched-stack-hint");
            ui.horizontal_wrapped(|ui| {
                for stack in &vault.overview.stacks {
                    let target = ExamTarget::Stack(stack.folder.clone());
                    let active = f.targets.contains(&target);
                    let count = stack.cards + stack.questions + stack.notes;
                    let label = format!("{} ({count})", stack.title);
                    if ui
                        .selectable_label(active, label)
                        .on_hover_text(&stack_hint)
                        .clicked()
                    {
                        send(out, ExamSchedMsg::ToggleStack(stack.folder.clone()));
                    }
                }
            });
        }

        draw_preview(lang, f, &p, ui);

        if let Some(err) = &f.error {
            ui.add_space(4.0);
            ui.colored_label(p.danger, err);
        }

        draw_actions(lang, ui, out);
    });
}
