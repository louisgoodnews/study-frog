//! Stored form of a preparation window, and the corrupt-row error.

use crate::error::StoreError;
use studyfrog_calendar::exam_plan::PrepWindow;

/// Build the error for a stored value that cannot be read back.
pub(super) fn corrupt(what: &str, v: &str) -> StoreError {
    StoreError::Corrupt(format!("{what}: {v:?}"))
}

/// The stored mode, weeks and reasons of a preparation window.
pub(super) fn encode_window(w: &PrepWindow) -> (&'static str, u16, String) {
    match w {
        PrepWindow::UserWeeks(weeks) => ("user", *weeks, "[]".to_owned()),
        PrepWindow::Proposed { weeks, reasons } => (
            "proposed",
            *weeks,
            serde_json::to_string(reasons).unwrap_or_else(|_| "[]".to_owned()),
        ),
    }
}

/// Rebuild a preparation window from its stored mode, weeks and reasons.
pub(super) fn decode_window(
    mode: &str,
    weeks: u16,
    reasons_json: &str,
) -> Result<PrepWindow, StoreError> {
    match mode {
        "user" => Ok(PrepWindow::UserWeeks(weeks)),
        "proposed" => {
            let reasons: Vec<String> = serde_json::from_str(reasons_json)
                .map_err(|e| corrupt("reasons_json", &e.to_string()))?;
            Ok(PrepWindow::Proposed { weeks, reasons })
        }
        other => Err(corrupt("window_mode", other)),
    }
}
