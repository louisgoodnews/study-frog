//! The steps of the first-run tutorial, in the order they are shown.

use super::{Goal, Step};
use crate::state::Screen;

/// The first-run tutorial.
pub const FIRST_STEPS: [Step; 4] = [
    Step {
        title: "Create a stack",
        text: "A stack holds what you learn for one subject. Press \"+ Create\" in the top bar, choose Stack as the type, give it a name and create it.",
        screen: Screen::Library,
        goal: Goal::Stack,
    },
    Step {
        title: "Create a card",
        text: "Press \"+ Create\" again, keep Card as the type, choose your stack as the parent, and write a question on the front and the answer on the back.",
        screen: Screen::Library,
        goal: Goal::Item,
    },
    Step {
        title: "Rehearse it",
        text: "Pick your stack, start the rehearsal, press Space to see the answer and rate how well you knew it with 1 to 4.",
        screen: Screen::Rehearse,
        goal: Goal::Rating,
    },
    Step {
        title: "Plan a session",
        text: "Choose a day in the calendar and add a study session for your stack, so StudyFrog reminds you.",
        screen: Screen::Calendar,
        goal: Goal::Session,
    },
];
