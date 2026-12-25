//! The exam part of the assistant screen: choose stacks and a length, answer, record the verdicts.

use std::borrow::Cow;

use eframe::egui::{self, RichText};
use studyfrog_agent::exam::Verdict;
use studyfrog_agent::provider::Role;

use crate::agent_types::AgentMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::agent_wiki::{busy, scope, send};
use crate::view::widgets::text_field;
use crate::view::{home_hero, kit};

/// Returns the plain-words label of an exam verdict: correct, partly right or not right.
fn verdict_word(lang: &LangState, v: Verdict) -> Cow<'_, str> {
    let key = match v {
        Verdict::Correct => "ui-agent-exam-verdict-correct",
        Verdict::Partial => "ui-agent-exam-verdict-partial",
        Verdict::Incorrect => "ui-agent-exam-verdict-incorrect",
    };
    label(lang, key)
}

/// Be examined: choose stacks and a length, answer, then record the verdicts.
pub fn exam(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (a, lang) = (&state.agent, &state.lang);
    let weak = palette_of(ui).text_weak;
    scope(state, ui, out);
    let count_lbl = label(lang, "ui-agent-exam-count-label");
    let count_hint = label(lang, "ui-agent-exam-count-hint");
    if let Some(t) = text_field(ui, &count_lbl, &a.exam_count, &count_hint, 1) {
        send(out, AgentMsg::ExamCount(t));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                !a.busy,
                egui::Button::new(label(lang, "ui-agent-exam-start").into_owned()),
            )
            .on_hover_text(label(lang, "ui-agent-exam-start-hint").into_owned())
            .clicked()
        {
            send(out, AgentMsg::StartExam);
        }
        busy(lang, a, ui);
    });
    for m in a.exam.chat.iter().skip(1) {
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let key = if m.role == Role::User {
                "ui-agent-chat-you"
            } else {
                "ui-agent-exam-examiner"
            };
            ui.label(RichText::new(label(lang, key)).small().color(weak));
            ui.add(egui::Label::new(&m.content).wrap());
        });
    }
    if !a.exam.items.is_empty() && a.exam.results.is_none() {
        let ans_lbl = label(lang, "ui-agent-exam-your-answer");
        if let Some(t) = text_field(ui, &ans_lbl, &a.exam.input, "", 3) {
            send(out, AgentMsg::ExamInput(t));
        }
        if ui
            .add_enabled(
                !a.busy,
                egui::Button::new(label(lang, "ui-agent-exam-send-answer").into_owned()),
            )
            .on_hover_text(label(lang, "ui-agent-exam-send-answer-hint").into_owned())
            .clicked()
        {
            send(out, AgentMsg::ExamSend);
        }
    }
    if let Some(results) = &a.exam.results {
        kit::section(ui, &label(lang, "ui-agent-exam-result"));
        for r in results {
            let title = a
                .exam
                .items
                .iter()
                .find(|i| i.uid == r.uid)
                .map_or(r.uid.as_str(), |i| i.prompt.as_str());
            let verdict = verdict_word(lang, r.verdict);
            ui.label(label_args(
                lang,
                "ui-agent-exam-result-line",
                &[("title", title), ("verdict", verdict.as_ref())],
            ));
        }
        match a.exam.recorded {
            Some(n) => ui.label(label_args(
                lang,
                "ui-agent-exam-recorded",
                &[("n", &n.to_string())],
            )),
            None => {
                ui.label(RichText::new(label(lang, "ui-agent-exam-record-note")).color(weak));
                if kit::primary_button(ui, &label(lang, "ui-agent-exam-record"))
                    .on_hover_text(label(lang, "ui-agent-exam-record-hint").into_owned())
                    .clicked()
                {
                    send(out, AgentMsg::RecordExam);
                }
                ui.label(String::new())
            }
        };
    }
}
