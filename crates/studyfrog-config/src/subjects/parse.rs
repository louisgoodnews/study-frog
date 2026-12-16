//! Reading `subjects.toml`: the raw file layout, and the parse that checks what it says.

use serde::Deserialize;

use crate::error::{ConfigError, config_error, from_toml};

use super::check::book_problem;
use super::model::{Subject, SubjectBook};

/// The top of the file as written: its teacher and subject tables.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    #[serde(default)]
    teacher: Vec<RawTeacher>,
    #[serde(default)]
    subject: Vec<RawSubject>,
}

/// One `[[teacher]]` table as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTeacher {
    name: String,
}

/// One `[[subject]]` table as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSubject {
    name: String,
    teacher: Option<String>,
}

/// Parse `subjects.toml`. Unknown keys, repeated names and unknown teachers are errors.
pub fn parse_subjects(text: &str) -> Result<SubjectBook, ConfigError> {
    let raw: RawFile = toml::from_str(text).map_err(|e| from_toml(text, &e))?;
    let book = SubjectBook {
        teachers: raw.teacher.into_iter().map(|t| t.name).collect(),
        subjects: raw
            .subject
            .into_iter()
            .map(|s| Subject {
                name: s.name,
                teacher: s.teacher,
            })
            .collect(),
    };
    match book_problem(&book) {
        Some(why) => Err(config_error(None, why)),
        None => Ok(book),
    }
}
