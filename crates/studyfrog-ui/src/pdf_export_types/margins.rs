//! The margin presets of the PDF export dialog.

use studyfrog_pdf::write::{Margins, default_margins};

/// Normal / standard 54 pt margins.
pub fn margins_normal() -> Margins {
    default_margins()
}

/// Narrow / compact 36 pt margins.
pub fn margins_narrow() -> Margins {
    Margins {
        top: 36.0,
        bottom: 36.0,
        left: 36.0,
        right: 36.0,
    }
}

/// Wide 72 pt margins.
pub fn margins_wide() -> Margins {
    Margins {
        top: 72.0,
        bottom: 72.0,
        left: 72.0,
        right: 72.0,
    }
}
