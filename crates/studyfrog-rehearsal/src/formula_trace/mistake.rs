//! The typical mistakes a student makes on the standard error, and the sentence each one gets.

/// The typical mistakes the diagnosis can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mistake {
    /// The square root was left out.
    ForgotRoot,
    /// The variance `s_x^2` was used where the standard deviation belongs.
    UsedVariance,
    /// The subtraction was done the wrong way round: `r_xx - 1`.
    InvertedSubtraction,
    /// The value is close to correct but rounded too early.
    Rounding,
    /// The value matches no known mistake.
    Unexplained,
}

/// The sentence the student reads for a mistake.
pub fn mistake_message(m: Mistake) -> &'static str {
    match m {
        Mistake::ForgotRoot => {
            "You left out the square root. The standard error needs sqrt(1 - r), not 1 - r."
        }
        Mistake::UsedVariance => {
            "You used the variance (s squared). The standard error multiplies the standard deviation s, not s squared."
        }
        Mistake::InvertedSubtraction => {
            "Subtract the reliability from 1, not the other way round: 1 - r."
        }
        Mistake::Rounding => {
            "This is close: check the rounding. Keep more decimals until the last step."
        }
        Mistake::Unexplained => {
            "This step does not match the formula. Check it against the formula and try again."
        }
    }
}
