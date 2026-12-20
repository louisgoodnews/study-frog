//! Line grouping: the strokes of one page are sorted by their vertical centre, and a stroke joins the open
//! line when its centre lies within [`LINE_GAP_FACTOR`] times the line's mean height of the line's centre.
//! Otherwise it starts a new line. The factor is a heuristic and is not measured yet (STORY-0267, open).

use studyfrog_config::pdf_ink::Stroke;

/// How far a stroke's centre may lie from its line's centre, as a multiple of the line's mean stroke height.
/// Not measured: the value is a placeholder until the owner's samples exist (DEC-0018).
pub const LINE_GAP_FACTOR: f32 = 1.0;

/// A line being built: its strokes and the running sums of their centres and heights.
struct Open<'a> {
    strokes: Vec<&'a Stroke>,
    sum_centre: f32,
    sum_height: f32,
}

/// The vertical centre and height of a stroke, in points. A stroke with no height counts as one point tall.
fn vertical(stroke: &Stroke) -> (f32, f32) {
    let lo = stroke
        .points
        .iter()
        .map(|p| p.y)
        .fold(f32::INFINITY, f32::min);
    let hi = stroke
        .points
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max);
    ((lo + hi) / 2.0, (hi - lo).max(1.0))
}

/// The mean centre of an open line.
fn centre_of(line: &Open<'_>) -> f32 {
    line.sum_centre / line.strokes.len() as f32
}

/// The mean height of an open line.
fn height_of(line: &Open<'_>) -> f32 {
    line.sum_height / line.strokes.len() as f32
}

/// Groups the strokes of one page into lines, top to bottom; each line's strokes are in drawing order.
/// Strokes with no points are left out.
pub fn group_lines<'a>(strokes: &[&'a Stroke]) -> Vec<Vec<&'a Stroke>> {
    let mut sorted: Vec<(&'a Stroke, f32, f32)> = strokes
        .iter()
        .filter(|s| !s.points.is_empty())
        .map(|s| {
            let (centre, height) = vertical(s);
            (*s, centre, height)
        })
        .collect();
    sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut open: Vec<Open<'a>> = Vec::new();
    for (stroke, centre, height) in sorted {
        let joins = open.last().is_some_and(|line| {
            (centre - centre_of(line)).abs() <= LINE_GAP_FACTOR * height_of(line)
        });
        if !joins {
            open.push(Open {
                strokes: vec![stroke],
                sum_centre: centre,
                sum_height: height,
            });
            continue;
        }
        if let Some(line) = open.last_mut() {
            line.strokes.push(stroke);
            line.sum_centre += centre;
            line.sum_height += height;
        }
    }
    open.into_iter()
        .map(|mut line| {
            line.strokes.sort_by_key(|s| s.id);
            line.strokes
        })
        .collect()
}
