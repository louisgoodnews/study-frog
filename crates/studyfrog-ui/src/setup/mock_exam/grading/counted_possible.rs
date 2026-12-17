use super::*;

/// Points available for a question in the total: none when it is not counted.
pub fn counted_possible(g: &Graded) -> u32 {
    if g.counted { g.possible } else { 0 }
}

/// The exam's total: points, percentage and grade at this pass mark.
pub fn total(graded: &[Graded], pass_mark: f32) -> ExamResult {
    let earned: Vec<u32> = graded.iter().map(|g| g.earned).collect();
    let possible: Vec<u32> = graded.iter().map(counted_possible).collect();
    exam_result(&earned, &possible, pass_mark)
}

/// Points earned and available per topic, in the order topics first appear.
pub fn breakdown(graded: &[Graded]) -> Vec<(String, u32, u32)> {
    let mut out: Vec<(String, u32, u32)> = Vec::new();
    for g in graded {
        match out.iter_mut().find(|(t, _, _)| *t == g.topic) {
            Some(row) => {
                row.1 += g.earned;
                row.2 += counted_possible(g);
            }
            None => out.push((g.topic.clone(), g.earned, counted_possible(g))),
        }
    }
    out
}

/// Points earned and available per item format, in the order formats first appear.
pub fn breakdown_by_format(graded: &[Graded]) -> Vec<(ExamItemFormat, u32, u32)> {
    let mut out: Vec<(ExamItemFormat, u32, u32)> = Vec::new();
    for g in graded {
        match out.iter_mut().find(|(f, _, _)| *f == g.format) {
            Some(row) => {
                row.1 += g.earned;
                row.2 += counted_possible(g);
            }
            None => out.push((g.format, g.earned, counted_possible(g))),
        }
    }
    out
}
