use super::*;

/// Pushes an exam scheduler message, wrapped as a plan message, onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ExamSchedMsg) {
    out.push(Msg::Plan(PlanMsg::ExamSched(m)));
}
