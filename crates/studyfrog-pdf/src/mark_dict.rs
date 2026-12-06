//! The annotation dictionaries written for one mark.

use lopdf::{Dictionary, Object, dictionary};

use crate::annotate::{Mark, MarkKind};
use crate::render::PageRect;

/// The annotation dictionary for one mark on a page of the given top and left edges.
pub(crate) fn annotation(mark: &Mark, top: f32, left: f32) -> Dictionary {
    let flip = |r: &PageRect| {
        [
            left + r.x,
            top - r.y - r.height,
            left + r.x + r.width,
            top - r.y,
        ]
    };
    let boxes: Vec<[f32; 4]> = mark.rects.iter().map(flip).collect();
    let rect = boxes
        .iter()
        .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        });
    let color = Object::Array(mark.color.iter().map(|c| Object::Real(*c)).collect());
    let contents = crate::edit::pdf_text_object(&mark.contents);
    match mark.kind {
        MarkKind::Highlight => {
            let quads: Vec<Object> = boxes
                .iter()
                .flat_map(|b| [b[0], b[3], b[2], b[3], b[0], b[1], b[2], b[1]])
                .map(Object::Real)
                .collect();
            dictionary! {
                "Type" => "Annot", "Subtype" => "Highlight", "F" => 4,
                "Rect" => Object::Array(rect.iter().map(|v| Object::Real(*v)).collect()),
                "QuadPoints" => Object::Array(quads), "C" => color, "Contents" => contents,
            }
        }
        MarkKind::Note => {
            let at = [rect[0], rect[3] - 20.0, rect[0] + 20.0, rect[3]];
            dictionary! {
                "Type" => "Annot", "Subtype" => "Text", "Name" => "Note", "F" => 4,
                "Rect" => Object::Array(at.iter().map(|v| Object::Real(*v)).collect()),
                "C" => color, "Contents" => contents,
            }
        }
    }
}
