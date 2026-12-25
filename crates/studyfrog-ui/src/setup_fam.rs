//! The familiarity filter of the run setup.

use studyfrog_core::plan::DifficultyRange;

use crate::setup_form::SetupForm;
use crate::view::help::{tr, tr_args};

/// Parses the trimmed text as a number, or reports that the named value must be a number.
pub(crate) fn number<T: std::str::FromStr>(text: &str, what: &str) -> Result<T, String> {
    text.trim()
        .parse()
        .map_err(|_| tr_args("setup-val-must-be-number", &[("what", what)]))
}

/// Reads the optional limit from the form: nothing when blank, an error when it is zero or not a number, otherwise the number.
pub(crate) fn limit(f: &SetupForm) -> Result<Option<u32>, String> {
    if f.limit.trim().is_empty() {
        return Ok(None);
    }
    match number::<u32>(&f.limit, &tr("setup-val-field-limit"))? {
        0 => Err(tr("setup-val-limit-min")),
        n => Ok(Some(n)),
    }
}

/// The bound the form asks for, as a fraction; `None` when the filter is off.
pub fn familiarity_bound(f: &SetupForm) -> Result<Option<f32>, String> {
    if !f.fam_on {
        return Ok(None);
    }
    let percent = number::<f32>(&f.fam_below, &tr("setup-val-field-familiarity"))?;
    if !(1.0..=100.0).contains(&percent) {
        return Err(tr("setup-val-fam-range"));
    }
    Ok(Some(percent / 100.0))
}

/// The difficulty range the form asks for; `None` when the filter is off.
pub fn difficulty(f: &SetupForm) -> Result<Option<DifficultyRange>, String> {
    if !f.difficulty_on {
        return Ok(None);
    }
    let (min, max): (f32, f32) = (
        number(&f.diff_min, &tr("setup-val-field-diff-min"))?,
        number(&f.diff_max, &tr("setup-val-field-diff-max"))?,
    );
    if !(1.0..=10.0).contains(&min) || !(1.0..=10.0).contains(&max) || min > max {
        return Err(tr("setup-val-diff-range"));
    }
    Ok(Some(DifficultyRange { min, max }))
}
