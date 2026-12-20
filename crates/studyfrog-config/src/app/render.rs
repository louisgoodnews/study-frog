//! The text of `app.toml`: the settings that differ from the defaults, written as TOML.

use studyfrog_core::settings::{AnswerEngine, AppSettings, answer_engine_name};

use crate::values::toml_string;

/// Render settings as `app.toml`.
pub fn render_app_settings(s: &AppSettings) -> String {
    let mut out = String::from("# StudyFrog application settings (this machine and user).\n");
    if let Some(v) = &s.vault {
        out.push_str(&format!("vault = {}\n", toml_string(v)));
    }
    if !s.recent.is_empty() {
        let items: Vec<String> = s.recent.iter().map(|p| toml_string(p)).collect();
        out.push_str(&format!("recent = [{}]\n", items.join(", ")));
    }
    out.push_str(&crate::app_lines::choice_grading_line(s.choice_grading));
    if s.answer_engine != AnswerEngine::default() {
        out.push_str(&format!(
            "answer_engine = \"{}\"\n",
            answer_engine_name(s.answer_engine)
        ));
    }
    out.push_str(&reading_lines(s));
    if s.views_untracked {
        out.push_str("track_views = false\n");
    }
    if !s.stack_tabs.is_empty() {
        let items: Vec<String> = s.stack_tabs.iter().map(|t| toml_string(t)).collect();
        out.push_str(&format!("stack_tabs = [{}]\n", items.join(", ")));
    }
    if s.tutorial_offered {
        out.push_str("tutorial_offered = true\n");
    }
    if s.calendar_reviews_off {
        out.push_str("calendar_reviews = false\n");
    }
    if s.slow_answer_notice_off {
        out.push_str("slow_answer_notice = false\n");
    }
    out.push_str(&crate::app_lines::companion_lines(s));
    out.push_str(&crate::app_lines::speech_line(s));
    if s.speech_notice_acknowledged {
        out.push_str("speech_notice_acknowledged = true\n");
    }
    out.push_str(&crate::app_lines::language_line(s));
    if let Some(columns) = &s.library_columns {
        out.push_str(&format!("library_columns = {}\n", toml_string(columns)));
    }
    if let Some(tab) = &s.settings_tab {
        out.push_str(&format!("settings_tab = {}\n", toml_string(tab)));
    }
    out.push_str(&crate::app_appearance::render(&s.appearance));
    // Tables come last: keys after a table header would belong to it.
    for b in &s.memory_best {
        out.push_str(&format!(
            "\n[[memory_best]]\nvault = {}\nstack = {}\nbest_ms = {}\n",
            toml_string(&b.vault),
            toml_string(&b.stack),
            b.best_ms
        ));
    }
    out
}

/// The reading settings that are set: the three percentages and minimum words, and the words per minute.
fn reading_lines(s: &AppSettings) -> String {
    let mut out = String::new();
    for (key, value) in [
        ("reading_fast_percent", s.reading.fast_percent),
        ("reading_slow_percent", s.reading.slow_percent),
        ("reading_min_words", s.reading.min_words),
    ] {
        if let Some(v) = value {
            out.push_str(&format!("{key} = {v}\n"));
        }
    }
    if let Some(w) = s.reading_wpm {
        out.push_str(&format!("reading_wpm = {w}\n"));
    }
    out
}
