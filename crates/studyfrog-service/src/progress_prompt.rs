//! The plain-language progress prompt (STORY-0254): the measured numbers written as everyday sentences, and the
//! instructions that keep the assistant to those numbers. Pure: no vault, no clock.

use studyfrog_report::calibration_types::CalibrationBias;

use crate::progress_report::{Confidence, ProgressMetrics};

/// What the assistant must do with the study data.
pub const INSTRUCTIONS: &str = "You are StudyFrog's study coach. Explain the study data below to a learner who has no background in statistics or memory science.

Rules:
1. Use only the numbers that appear in the study data. Do not invent, estimate or add numbers. If a figure is missing, say it is not measured yet.
2. Do not use jargon (for example stability, difficulty, leech, calibration, forecast) without explaining it in everyday words.
3. Answer in Markdown with exactly these headings: ## How you are doing, ## What is going well, ## Where to focus, ## Next steps.
4. Under \"Where to focus\" name at most three things, taken from the data. Under \"Next steps\" give three short, concrete actions.
5. Use short bullet points and keep the whole answer under 300 words. Give no medical or psychological advice.";

/// The reading of a bias, in everyday words.
fn bias_words(bias: CalibrationBias) -> &'static str {
    match bias {
        CalibrationBias::Overconfident => "more sure of your answers than your results justify",
        CalibrationBias::Underconfident => "less sure of your answers than your results justify",
        CalibrationBias::WellCalibrated => "about as sure as your results justify",
    }
}

/// A percentage with no decimals, as the study data quotes it.
fn pct(v: f32) -> String {
    format!("{:.0}%", v)
}

/// The line about remembering, or that there is not enough data.
fn recall_line(m: &ProgressMetrics) -> String {
    match m.recall_percent {
        Some(p) => format!(
            "Remembering: when you came back to an item after a gap, you remembered it {} of the time.",
            pct(p)
        ),
        None => "Remembering: not measured yet, there are too few reviews.".to_owned(),
    }
}

/// The line about self-ratings against results.
fn confidence_line(c: &Confidence) -> String {
    let mut line = format!("Confidence: you were {}", bias_words(c.bias));
    if let (Some(s), Some(m)) = (c.self_percent, c.measured_percent) {
        line.push_str(&format!(
            " (you rated yourself {} and remembered {})",
            pct(s),
            pct(m)
        ));
    }
    line.push('.');
    line
}

/// Each item with its percentage, or nothing when the list is empty.
fn list_of<T>(items: &[T], f: impl Fn(&T) -> String) -> String {
    items.iter().map(f).collect::<Vec<_>>().join(", ")
}

/// The study data as plain sentences, one per line; every number comes from `m`.
pub fn context_of(m: &ProgressMetrics) -> String {
    let mut lines = vec![
        format!(
            "Reviews: {} in total, {} today.",
            m.reviews_total, m.reviews_today
        ),
        format!(
            "Study streak: {} days in a row with at least one review.",
            m.streak_days
        ),
        format!(
            "Due now: {} items are waiting for review and {} have never been studied. Today's run holds {} items.",
            m.due_now, m.new_items, m.ready_today
        ),
        recall_line(m),
        format!(
            "Next week: about {:.0} reviews are expected.",
            m.expected_next_week
        ),
    ];
    if let Some(c) = &m.confidence {
        lines.push(confidence_line(c));
    }
    if m.stubborn_total > 0 {
        lines.push(format!(
            "Stubborn items (often forgotten or slow): {} in total. The strongest: {}.",
            m.stubborn_total,
            m.stubborn.join(", ")
        ));
    }
    if !m.weak_spots.is_empty() {
        let spots = list_of(&m.weak_spots, |w| {
            format!("{} ({} known)", w.title, pct(f32::from(w.familiar_percent)))
        });
        lines.push(format!("Items you know least: {spots}."));
    }
    if !m.busy_stacks.is_empty() {
        let stacks = list_of(&m.busy_stacks, |s| format!("{} ({} due)", s.title, s.due));
        lines.push(format!("Stacks with the most waiting: {stacks}."));
    }
    lines.join("\n")
}

/// The whole prompt: the instructions, then the study data. Ready to paste into any AI chat.
pub fn prompt_of(m: &ProgressMetrics) -> String {
    format!("{INSTRUCTIONS}\n\n## Study data\n\n{}\n", context_of(m))
}
