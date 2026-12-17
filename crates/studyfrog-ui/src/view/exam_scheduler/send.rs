use super::*;

pub(in super::super) fn send(out: &mut Vec<Msg>, m: ExamSchedMsg) {
    out.push(Msg::Plan(PlanMsg::ExamSched(m)));
}
