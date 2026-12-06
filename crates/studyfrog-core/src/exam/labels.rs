//! The names of an exam grade: the letter, the German grade, the words and the badge text.

use super::{ExamGrade, GRADE_BANDS};

/// The international letter, also the persisted name: `A+` ... `F`.
pub fn grade_letter(g: ExamGrade) -> &'static str {
    match g {
        ExamGrade::APlus => "A+",
        ExamGrade::A => "A",
        ExamGrade::AMinus => "A-",
        ExamGrade::BPlus => "B+",
        ExamGrade::B => "B",
        ExamGrade::BMinus => "B-",
        ExamGrade::C => "C",
        ExamGrade::D => "D",
        ExamGrade::F => "F",
    }
}

/// Inverse of [`grade_letter`].
pub fn grade_from_letter(letter: &str) -> Option<ExamGrade> {
    GRADE_BANDS
        .iter()
        .map(|(g, _)| *g)
        .find(|g| grade_letter(*g) == letter)
}

/// The German university grade: `1+` ... `5.0`.
pub fn grade_german(g: ExamGrade) -> &'static str {
    match g {
        ExamGrade::APlus => "1+",
        ExamGrade::A => "1.0",
        ExamGrade::AMinus => "1.3",
        ExamGrade::BPlus => "1.7",
        ExamGrade::B => "2.0",
        ExamGrade::BMinus => "2.3",
        ExamGrade::C => "3.0",
        ExamGrade::D => "4.0",
        ExamGrade::F => "5.0",
    }
}

/// The grade in words, German first.
pub fn grade_words(g: ExamGrade) -> &'static str {
    match g {
        ExamGrade::APlus => "Sehr gut+ (very good)",
        ExamGrade::A | ExamGrade::AMinus => "Sehr gut (very good)",
        ExamGrade::BPlus | ExamGrade::B | ExamGrade::BMinus => "Gut (good)",
        ExamGrade::C => "Befriedigend (satisfactory)",
        ExamGrade::D => "Ausreichend (sufficient)",
        ExamGrade::F => "Nicht bestanden (failed)",
    }
}

/// The badge text, `A- / 1.3`.
pub fn grade_badge(g: ExamGrade) -> String {
    format!("{} / {}", grade_letter(g), grade_german(g))
}
