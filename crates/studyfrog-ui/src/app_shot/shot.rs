//! What a screenshot captures: its target, the frame counts that pace it, and the theme it is taken in.

use std::path::PathBuf;

/// Frames to wait for the vault to open and its data to load before going to the screen.
pub(in crate::app_shot) const SETTLE: u32 = 40;
/// Frames to wait on the screen before taking the picture.
pub(in crate::app_shot) const DRAW: u32 = 40;
/// Frames after going to `run` before its run is started (the count of matching items must have arrived).
pub(in crate::app_shot) const START: u32 = 10;

/// What to capture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shot {
    /// Where to write the PNG.
    pub path: PathBuf,
    /// The screen: `home`, `library`, `rehearse`, `settings`, `help`, `calendar`, `board`, `reports`, `agent`, or
    /// `run` (opens Rehearse and starts a run of everything), `exam-setup`, `exam` (an exam with a draft answer),
    /// `exam-result` (an exam answered to the end), `reports:<tab>` (a tab of the reports: `performance`, `memory`,
    /// `familiarity`, `calibration`, `cognitive`, `runs`, `habits`, `leeches`, `workload`, `bio`), `stack:<folder>`, `stack-menu:<folder>` (that stack's More actions menu open, STORY-0260) or `item:<ULID>`, `achievements:<folder>|global` (filtered), `prompts:<category>` (the item page), `extract:<ULID>` (a note's sync preview), `run-answer` (a run with the first answer shown), `focus`, `focus-done` (the focus timer), `contrast:<ULID>,<ULID>` and `compare:<ULID>,<ULID>` (a contrastive drill,
    /// fresh or matched and checked), `pdf:<path>[@<zoom>][+pages]` (the PDF viewer, `app_shot_pdf`),
    /// `pdf-ink:<path>[@<zoom>]` (the same in write mode, with one stroke drawn on the page);
    /// `None` keeps the first screen.
    pub screen: Option<String>,
    /// Frames drawn so far.
    pub frames: u32,
    /// Frames the picture was held back for the PDF viewer's renders.
    pub waited: u32,
    /// The theme to take the picture in, whatever the saved settings say (nothing is saved).
    pub theme: Option<studyfrog_core::appearance::ThemeChoice>,
    /// The window's size in points asked for with `--size`, restored when the desktop maximises the new window.
    pub size: Option<(u32, u32)>,
}

/// The theme named on the command line: `dark`, `light` or `system`.
pub fn theme_arg(word: &str) -> Option<studyfrog_core::appearance::ThemeChoice> {
    studyfrog_core::appearance::theme_from_name(word)
}
