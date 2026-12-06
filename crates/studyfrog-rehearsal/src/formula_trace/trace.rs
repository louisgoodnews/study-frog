//! Standard error of measurement as three named steps, with their values.

use crate::psychometric::standard_error_of_measurement;

/// One operation of the trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOp {
    /// `1 - r_xx`.
    OneMinusReliability,
    /// The square root of the previous value.
    SquareRoot,
    /// Multiply by the standard deviation `s_x`.
    MultiplyBySd,
}

/// One step with the value it produces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraceStep {
    /// The operation.
    pub op: StepOp,
    /// The value after the operation.
    pub value: f64,
}

/// The three steps of the standard error of measurement, with their values.
pub fn se_trace(s_x: f64, r_xx: f64) -> Vec<TraceStep> {
    let one_minus = 1.0 - r_xx;
    let root = one_minus.sqrt();
    vec![
        TraceStep {
            op: StepOp::OneMinusReliability,
            value: one_minus,
        },
        TraceStep {
            op: StepOp::SquareRoot,
            value: root,
        },
        TraceStep {
            op: StepOp::MultiplyBySd,
            value: standard_error_of_measurement(s_x, r_xx),
        },
    ]
}
