//! `app.toml`: per-user application settings, outside any vault.

use serde::Deserialize;
use studyfrog_core::choice_grading::{
    ChoiceGrading, choice_grading_from_name, choice_grading_name,
};
use studyfrog_core::settings::{
    AnswerEngine, AppSettings, MAX_READING_WPM as MAX_WPM, MIN_READING_WPM as MIN_WPM, MemoryBest,
    ReadingTuning, answer_engine_from_name, answer_engine_name,
};

use crate::error::{ConfigError, config_error, from_toml, line_of_key};
use crate::values::toml_string;

/// File name inside the user's StudyFrog config directory.
pub const APP_CONFIG_FILE: &str = "app.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMemoryBest {
    vault: String,
    stack: String,
    best_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawApp {
    vault: Option<String>,
    #[serde(default)]
    recent: Vec<String>,
    reading_wpm: Option<u32>,
    answer_engine: Option<String>,
    choice_grading: Option<String>,
    reading_fast_percent: Option<u32>,
    reading_slow_percent: Option<u32>,
    reading_min_words: Option<u32>,
    settings_tab: Option<String>,
    track_views: Option<bool>,
    library_columns: Option<String>,
    calendar_reviews: Option<bool>,
    slow_answer_notice: Option<bool>,
    stack_tabs: Option<Vec<String>>,
    tutorial_offered: Option<bool>,
    appearance: Option<crate::app_appearance::RawAppearance>,
    #[serde(default)]
    memory_best: Vec<RawMemoryBest>,
    companion_off: Option<bool>,
    companion_skin: Option<String>,
    touch_seen: Option<bool>,
}

/// `value` if it is inside `range`, else an error naming the key and its line.
fn in_range(
    text: &str,
    key: &str,
    value: Option<u32>,
    range: std::ops::RangeInclusive<u32>,
) -> Result<Option<u32>, ConfigError> {
    match value {
        Some(v) if !range.contains(&v) => Err(config_error(
            line_of_key(text, key),
            format!(
                "{key} must be between {} and {}, not {v}",
                range.start(),
                range.end()
            ),
        )),
        other => Ok(other),
    }
}

/// Parse `app.toml`. Unknown keys are errors.
pub fn parse_app_settings(text: &str) -> Result<AppSettings, ConfigError> {
    let raw: RawApp = toml::from_str(text).map_err(|e| from_toml(text, &e))?;
    if let Some(wpm) = raw.reading_wpm.filter(|w| !(MIN_WPM..=MAX_WPM).contains(w)) {
        let line = line_of_key(text, "reading_wpm");
        return Err(config_error(
            line,
            format!("reading_wpm must be between {MIN_WPM} and {MAX_WPM}, not {wpm}"),
        ));
    }
    let answer_engine = match raw.answer_engine.as_deref() {
        None => AnswerEngine::default(),
        Some(name) => answer_engine_from_name(name).ok_or_else(|| {
            config_error(
                line_of_key(text, "answer_engine"),
                format!("answer_engine must be \"auto\" or \"words\", not \"{name}\""),
            )
        })?,
    };
    let choice_grading = match raw.choice_grading.as_deref() {
        None => ChoiceGrading::default(),
        Some(name) => choice_grading_from_name(name).ok_or_else(|| {
            config_error(
                line_of_key(text, "choice_grading"),
                format!(
                    "choice_grading must be \"all-or-nothing\", \"zapechelnyuk\" or \"count-partial\", not \"{name}\""
                ),
            )
        })?,
    };
    let reading = ReadingTuning {
        fast_percent: in_range(
            text,
            "reading_fast_percent",
            raw.reading_fast_percent,
            10..=100,
        )?,
        slow_percent: in_range(
            text,
            "reading_slow_percent",
            raw.reading_slow_percent,
            100..=1000,
        )?,
        min_words: in_range(text, "reading_min_words", raw.reading_min_words, 1..=200)?,
    };
    Ok(AppSettings {
        first_run: false,
        reading,
        vault: raw.vault,
        recent: raw.recent,
        reading_wpm: raw.reading_wpm,
        answer_engine,
        choice_grading,
        settings_tab: raw.settings_tab,
        views_untracked: raw.track_views == Some(false),
        library_columns: raw.library_columns,
        calendar_reviews_off: raw.calendar_reviews == Some(false),
        slow_answer_notice_off: raw.slow_answer_notice == Some(false),
        stack_tabs: raw.stack_tabs.unwrap_or_default(),
        tutorial_offered: raw.tutorial_offered == Some(true),
        appearance: crate::app_appearance::parse(text, raw.appearance)?,
        memory_best: raw
            .memory_best
            .into_iter()
            .map(|b| MemoryBest {
                vault: b.vault,
                stack: b.stack,
                best_ms: b.best_ms,
            })
            .collect(),
        companion_off: raw.companion_off == Some(true),
        companion_skin: raw.companion_skin,
        touch_seen: raw.touch_seen == Some(true),
    })
}

/// The `choice_grading` line, empty for the default scheme (STORY-0231).
fn choice_grading_line(g: ChoiceGrading) -> String {
    if g == ChoiceGrading::default() {
        String::new()
    } else {
        format!("choice_grading = \"{}\"\n", choice_grading_name(g))
    }
}

/// Render companion settings lines for `app.toml`.
fn companion_lines(s: &AppSettings) -> String {
    let mut out = String::new();
    if s.companion_off {
        out.push_str("companion_off = true\n");
    }
    if let Some(skin) = &s.companion_skin {
        out.push_str(&format!("companion_skin = {}\n", toml_string(skin)));
    }
    if s.touch_seen {
        out.push_str("touch_seen = true\n");
    }
    out
}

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
    out.push_str(&choice_grading_line(s.choice_grading));
    if s.answer_engine != AnswerEngine::default() {
        out.push_str(&format!(
            "answer_engine = \"{}\"\n",
            answer_engine_name(s.answer_engine)
        ));
    }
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
    out.push_str(&companion_lines(s));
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
