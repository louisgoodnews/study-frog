//! Link annotations of one page: web links and links to headings of the same document.

use lopdf::{Document, Object, ObjectId, StringFormat, dictionary};
use studyfrog_md::blocks::Link;

use super::primitives::{LayoutItem, LayoutPage, PagedDocument};

/// The link annotations for the links of one page; headings are found by title in the document.
pub(super) fn collect_page_links(
    page: &LayoutPage,
    page_ids: &[ObjectId],
    doc_layout: &PagedDocument,
    doc: &mut Document,
) -> Vec<Object> {
    let mut annots = Vec::new();
    let page_h = page.height;

    for item in &page.items {
        if let LayoutItem::Text(line) = item {
            let mut cur_x = line.x;
            for run in &line.runs {
                if let Some(ref link) = run.link {
                    let y_bottom = page_h - (line.y + line.height);
                    let y_top = page_h - line.y;
                    let rect = vec![
                        (cur_x as i64).into(),
                        (y_bottom as i64).into(),
                        ((cur_x + run.width) as i64).into(),
                        (y_top as i64).into(),
                    ];

                    match link {
                        Link::Url(url) => {
                            let annot = doc.add_object(dictionary! {
                                "Type" => "Annot",
                                "Subtype" => "Link",
                                "Rect" => rect,
                                "Border" => vec![0.into(), 0.into(), 0.into()],
                                "A" => dictionary! {
                                    "S" => "URI",
                                    "URI" => Object::String(url.as_bytes().to_vec(), StringFormat::Literal),
                                },
                            });
                            annots.push(Object::Reference(annot));
                        }
                        Link::Wiki(target) => {
                            if let Some(dest) = doc_layout.headings.iter().find(|h| {
                                h.title.eq_ignore_ascii_case(target)
                                    && h.page_index < page_ids.len()
                            }) {
                                let target_page_id = page_ids[dest.page_index];
                                let target_h = doc_layout
                                    .pages
                                    .get(dest.page_index)
                                    .map_or(841.89, |p| p.height);
                                let target_top = (target_h - dest.y).max(0.0);
                                let annot = doc.add_object(dictionary! {
                                    "Type" => "Annot",
                                    "Subtype" => "Link",
                                    "Rect" => rect,
                                    "Border" => vec![0.into(), 0.into(), 0.into()],
                                    "A" => dictionary! {
                                        "S" => "GoTo",
                                        "D" => vec![
                                            Object::Reference(target_page_id),
                                            "XYZ".into(),
                                            54.into(),
                                            (target_top as i64).into(),
                                            Object::Null,
                                        ],
                                    },
                                });
                                annots.push(Object::Reference(annot));
                            }
                        }
                        Link::Image(_) => {}
                    }
                }
                cur_x += run.width;
            }
        }
    }
    annots
}
