//! The steps of the first-run tutorial, in the order they are shown.

use super::{Goal, Step};
use crate::state::Screen;

/// The first-run tutorial.
pub const FIRST_STEPS: [Step; 4] = [
    Step {
        title: "ui-misc-tutorial-step-1-title",
        text: "ui-misc-tutorial-step-1-text",
        screen: Screen::Library,
        goal: Goal::Stack,
    },
    Step {
        title: "ui-misc-tutorial-step-2-title",
        text: "ui-misc-tutorial-step-2-text",
        screen: Screen::Library,
        goal: Goal::Item,
    },
    Step {
        title: "ui-misc-tutorial-step-3-title",
        text: "ui-misc-tutorial-step-3-text",
        screen: Screen::Rehearse,
        goal: Goal::Rating,
    },
    Step {
        title: "ui-misc-tutorial-step-4-title",
        text: "ui-misc-tutorial-step-4-text",
        screen: Screen::Calendar,
        goal: Goal::Session,
    },
];
