//! `studyfrog.toml`: vault-wide settings. Everything lives under `[srs]`; every key is optional.

use serde::Deserialize;
use studyfrog_core::scheduler::scheduler_name;
use studyfrog_core::settings::{VaultSettings, vault_settings_default};

use crate::error::{ConfigError, config_error, from_toml, line_of_key};
use crate::values::{float_text, retention_value, scheduler_value};

/// File name of the vault settings, at the vault root.
pub const VAULT_CONFIG_FILE: &str = "studyfrog.toml";

/// The scheduler section of a vault settings file as it is read from TOML.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSrs {
    scheduler: Option<String>,
    request_retention: Option<f64>,
    maximum_interval_days: Option<u32>,
    weights: Option<Vec<f64>>,
    familiarity_strength: Option<f64>,
    familiarity_threshold: Option<f64>,
    calibrated_start: Option<bool>,
}

/// The vault settings file as it is read from TOML, before it is checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVault {
    srs: Option<RawSrs>,
}

/// Reads the 21 scheduler weights from the vault settings, failing when the count or a value is wrong.
fn weights_value(text: &str, w: &[f64]) -> Result<[f32; 21], ConfigError> {
    let bad = |m: &str| config_error(line_of_key(text, "weights"), m.to_owned());
    if w.len() != 21 {
        return Err(bad("weights must list exactly 21 numbers (FSRS-6)"));
    }
    if w.iter().any(|x| !x.is_finite()) {
        return Err(bad("weights must be finite numbers"));
    }
    let mut out = [0.0_f32; 21];
    out.iter_mut().zip(w).for_each(|(o, x)| *o = *x as f32);
    Ok(out)
}

/// The familiarity strength: 0 to 10, finite; the default when absent.
fn strength_value(text: &str, value: Option<f64>, default: f32) -> Result<f32, ConfigError> {
    match value {
        None => Ok(default),
        Some(v) if v.is_finite() && (0.0..=10.0).contains(&v) => Ok(v as f32),
        Some(v) => Err(config_error(
            line_of_key(text, "familiarity_strength"),
            format!("familiarity_strength must be between 0 and 10, not {v}"),
        )),
    }
}

/// The familiarity threshold: 0 to 1, finite; the default when absent.
fn threshold_value(text: &str, value: Option<f64>, default: f32) -> Result<f32, ConfigError> {
    match value {
        None => Ok(default),
        Some(v) if v.is_finite() && (0.0..=1.0).contains(&v) => Ok(v as f32),
        Some(v) => Err(config_error(
            line_of_key(text, "familiarity_threshold"),
            format!("familiarity_threshold must be between 0 and 1, not {v}"),
        )),
    }
}

/// Parse and validate `studyfrog.toml`; keys that are absent fall back to the defaults.
pub fn parse_vault_settings(text: &str) -> Result<VaultSettings, ConfigError> {
    let raw: RawVault = toml::from_str(text).map_err(|e| from_toml(text, &e))?;
    let srs = raw.srs.unwrap_or(RawSrs {
        scheduler: None,
        request_retention: None,
        maximum_interval_days: None,
        weights: None,
        familiarity_strength: None,
        familiarity_threshold: None,
        calibrated_start: None,
    });
    let base = vault_settings_default();
    let max = srs
        .maximum_interval_days
        .unwrap_or(base.maximum_interval_days);
    if max == 0 {
        return Err(config_error(
            line_of_key(text, "maximum_interval_days"),
            "maximum_interval_days must be at least 1",
        ));
    }
    Ok(VaultSettings {
        scheduler: srs
            .scheduler
            .map(|n| scheduler_value(text, &n, "scheduler"))
            .transpose()?
            .unwrap_or(base.scheduler),
        request_retention: srs
            .request_retention
            .map(|r| retention_value(text, r, "request_retention"))
            .transpose()?
            .unwrap_or(base.request_retention),
        maximum_interval_days: max,
        calibrated_start: srs.calibrated_start.unwrap_or(base.calibrated_start),
        weights: srs.weights.map(|w| weights_value(text, &w)).transpose()?,
        familiarity_strength: strength_value(
            text,
            srs.familiarity_strength,
            base.familiarity_strength,
        )?,
        familiarity_threshold: threshold_value(
            text,
            srs.familiarity_threshold,
            base.familiarity_threshold,
        )?,
    })
}

/// Render settings as a complete `studyfrog.toml`.
pub fn render_vault_settings(s: &VaultSettings) -> String {
    let mut out = String::from("# StudyFrog vault settings.\n\n[srs]\n");
    out.push_str(&format!(
        "scheduler = \"{}\"\n",
        scheduler_name(s.scheduler)
    ));
    out.push_str(&format!(
        "request_retention = {}\n",
        float_text(s.request_retention)
    ));
    out.push_str(&format!(
        "maximum_interval_days = {}\n",
        s.maximum_interval_days
    ));
    out.push_str(&format!(
        "familiarity_strength = {}\n",
        float_text(s.familiarity_strength)
    ));
    out.push_str(&format!(
        "familiarity_threshold = {}\n",
        float_text(s.familiarity_threshold)
    ));
    out.push_str(&format!("calibrated_start = {}\n", s.calibrated_start));
    if let Some(w) = s.weights {
        let items: Vec<String> = w.iter().map(|x| float_text(*x)).collect();
        out.push_str(&format!("weights = [{}]\n", items.join(", ")));
    }
    out
}
