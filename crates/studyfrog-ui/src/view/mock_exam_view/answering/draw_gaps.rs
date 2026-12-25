use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Draws the prompt of a gap question with an input in place of each numbered gap.
pub(in super::super) fn draw_gaps(
    ui: &mut egui::Ui,
    q_idx: usize,
    q: &ExamQuestion,
    ans: Option<&ExamAnswer>,
    out: &mut Vec<Msg>,
) {
    let gaps = match ans {
        Some(ExamAnswer::Gaps(v)) => v.as_slice(),
        _ => &[],
    };
    let mut rest = q.prompt.as_str();
    let mut rendered = vec![false; q.gap_hints.len()];
    ui.horizontal_wrapped(|ui| {
        for (g_idx, done) in rendered.iter_mut().enumerate() {
            let marker = format!("[{}]", g_idx + 1);
            if let Some(pos) = rest.find(&marker) {
                let before = &rest[..pos];
                if !before.is_empty() {
                    ui.label(before);
                }
                gap_input(ui, q_idx, g_idx, q.gap_hints[g_idx].as_deref(), gaps, out);
                *done = true;
                rest = &rest[pos + marker.len()..];
            }
        }
        if !rest.is_empty() {
            ui.label(rest);
        }
    });
    for (g_idx, done) in rendered.into_iter().enumerate() {
        if !done {
            gap_input(ui, q_idx, g_idx, q.gap_hints[g_idx].as_deref(), gaps, out);
        }
    }
}

/// Draws the input for one gap of a question, using the gap's hint as placeholder, and sends each change.
pub(in super::super) fn gap_input(
    ui: &mut egui::Ui,
    q_idx: usize,
    g_idx: usize,
    hint: Option<&str>,
    gaps: &[String],
    out: &mut Vec<Msg>,
) {
    let mut val = gaps.get(g_idx).cloned().unwrap_or_default();
    let placeholder = hint.unwrap_or("...");
    let field = ui.add(
        TextEdit::singleline(&mut val)
            .hint_text(placeholder)
            .desired_width(130.0),
    );
    let q_s = (q_idx + 1).to_string();
    let g_s = (g_idx + 1).to_string();
    let label = ui_text_args("games-mock-gap-aria", &[("q", &q_s), ("g", &g_s)]);
    field.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, &label));
    if field.changed() {
        out.push(Msg::MockExam(MockExamMsg::AnswerGap(q_idx, g_idx, val)));
    }
}

/// Draws the options of a single-choice question as radio buttons.
pub(in super::super) fn draw_single(
    ui: &mut egui::Ui,
    q_idx: usize,
    q: &ExamQuestion,
    ans: Option<&ExamAnswer>,
    out: &mut Vec<Msg>,
) {
    ui.label(&q.prompt);
    let selected = match ans {
        Some(ExamAnswer::Single(s)) => *s,
        _ => None,
    };
    let q_s = (q_idx + 1).to_string();
    for (opt_idx, opt) in q.options.iter().enumerate() {
        let tag = choice_tag(opt_idx).to_string();
        let r = ui.radio(selected == Some(opt_idx), format!("{tag}. {opt}"));
        let label = ui_text_args(
            "games-mock-choice-aria",
            &[("q", &q_s), ("tag", &tag), ("opt", opt)],
        );
        r.widget_info(|| WidgetInfo::labeled(Role::RadioButton, true, &label));
        if r.clicked() {
            out.push(Msg::MockExam(MockExamMsg::AnswerSingle(q_idx, opt_idx)));
        }
    }
}

/// Draws the options of a multiple-choice question as checkboxes, with a note to select all that apply.
pub(in super::super) fn draw_multiple(
    ui: &mut egui::Ui,
    q_idx: usize,
    q: &ExamQuestion,
    ans: Option<&ExamAnswer>,
    out: &mut Vec<Msg>,
) {
    ui.label(&q.prompt);
    ui.weak(ui_text("games-mock-select-all"));
    let flags = match ans {
        Some(ExamAnswer::Multiple(v)) => v.as_slice(),
        _ => &[],
    };
    let q_s = (q_idx + 1).to_string();
    for (opt_idx, opt) in q.options.iter().enumerate() {
        let tag = choice_tag(opt_idx).to_string();
        let mut on = flags.get(opt_idx).copied().unwrap_or(false);
        let r = ui.checkbox(&mut on, format!("{tag}. {opt}"));
        let label = ui_text_args(
            "games-mock-choice-aria",
            &[("q", &q_s), ("tag", &tag), ("opt", opt)],
        );
        r.widget_info(|| WidgetInfo::labeled(Role::CheckBox, true, &label));
        if r.changed() {
            out.push(Msg::MockExam(MockExamMsg::AnswerMultiple(
                q_idx, opt_idx, on,
            )));
        }
    }
}
