//! The math drill (STORY-0184): a seeded standard-error problem, optional working rows, the check of
//! the working by the formula trace, and the full solution on demand. The formulas and the diagnosis
//! are in `studyfrog-rehearsal`. Pure: no egui, no I/O.
//!
//! `reduce` applies each message to the drill, and `verify` checks the working and the answer.

mod reduce;
mod verify;

use studyfrog_rehearsal::formula_gen::{FormulaExercise, generate_formula_exercise};
use studyfrog_rehearsal::formula_trace::Diagnosis;

use self::reduce::apply;

/// Relative tolerance for the final answer.
const ANSWER_TOL: f64 = 0.01;
/// The labels of the working rows, in trace order.
pub const STEP_LABELS: [&str; 3] = ["1 - r_xx", "sqrt(1 - r_xx)", "s_e"];

/// Messages of the math drill.
#[derive(Debug, Clone, PartialEq)]
pub enum MathMsg {
    /// Open the drill (a new exercise from the clock).
    Open,
    /// A working row was edited.
    Step(usize, String),
    /// The final answer was edited.
    Answer(String),
    /// A row was selected: the keypad types into it.
    Active(usize),
    /// Reveal the value of the next working row (a hint). The answer is not marked.
    Hint,
    /// A key of the keypad was pressed.
    Key(String),
    /// Check the working and the answer.
    Check,
    /// Show or hide the full solution.
    Solution,
    /// A new exercise.
    Next,
    /// Close the drill.
    Close,
}

/// The drill on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct MathDrill {
    /// The seed of the exercise (the same seed gives the same problem).
    pub seed: u64,
    /// The problem.
    pub exercise: FormulaExercise,
    /// The working rows, as typed.
    pub steps: [String; 3],
    /// The row the keypad types into.
    pub active: usize,
    /// The final answer, as typed.
    pub answer: String,
    /// The check of the working and the answer, once checked.
    pub feedback: Option<Feedback>,
    /// The full solution is shown.
    pub solution: bool,
    /// How many working rows have their value revealed by a hint, in order (0 to 3).
    pub hints: usize,
}

/// What the check said.
#[derive(Debug, Clone, PartialEq)]
pub struct Feedback {
    /// The trace's verdict on the working rows typed so far.
    pub diagnosis: Diagnosis,
    /// Whether the final answer is within tolerance.
    pub answer_correct: bool,
}

/// Handle a math-drill message.
pub fn update(state: &mut crate::state::State, msg: MathMsg) -> Vec<crate::effect::Effect> {
    state.rehearse.math = match msg {
        MathMsg::Open => Some(new_drill(state.wall_ms as u64)),
        MathMsg::Close => None,
        other => state.rehearse.math.clone().map(|d| apply(d, other)),
    };
    Vec::new()
}

/// A fresh drill for `seed`.
pub fn new_drill(seed: u64) -> MathDrill {
    MathDrill {
        seed,
        exercise: generate_formula_exercise(seed),
        steps: Default::default(),
        active: 0,
        answer: String::new(),
        feedback: None,
        solution: false,
        hints: 0,
    }
}
