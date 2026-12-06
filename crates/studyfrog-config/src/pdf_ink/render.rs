//! Writing the ink file: the header and the TOML text of each stroke, in page order.

use crate::pdf_ink_pointer::pointer_name;

use super::{INK_VERSION, InkFile, InkPoint, Stroke};

/// The TOML array of one point.
fn render_point(p: &InkPoint) -> String {
    match p.ms {
        Some(t) => format!("[{}, {}, {t}]", p.x, p.y),
        None => format!("[{}, {}]", p.x, p.y),
    }
}

/// The TOML text of one stroke.
fn render_stroke(s: &Stroke) -> String {
    let points: Vec<String> = s.points.iter().map(render_point).collect();
    let pointer = s.pointer.map_or(String::new(), |k| {
        format!("pointer = \"{}\"\n", pointer_name(k))
    });
    format!(
        "\n[[stroke]]\nid = {}\npage = {}\ncolor = \"{}\"\nwidth = {}\npoints = [{}]\n{pointer}",
        s.id,
        s.page + 1,
        s.color,
        s.width,
        points.join(", ")
    )
}

/// The file text for an ink file, strokes in page order.
pub fn render_ink(file: &InkFile) -> String {
    let mut out = format!(
        "# Ink written on the PDF next to this file (edited in StudyFrog). The PDF itself is never changed.\n\
         version = {INK_VERSION}\npdf_sha256 = \"{}\"\npdf_pages = {}\n",
        file.pdf_sha256, file.pdf_pages
    );
    let mut sorted: Vec<&Stroke> = file.strokes.iter().collect();
    sorted.sort_by_key(|s| (s.page, s.id));
    sorted
        .into_iter()
        .for_each(|s| out.push_str(&render_stroke(s)));
    out
}
