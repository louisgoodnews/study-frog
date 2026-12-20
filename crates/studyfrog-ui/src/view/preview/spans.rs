//! The text of a paragraph or heading in the preview: each span styled and wrapped, and linked when
//! it is a wiki link, a PDF link, a web link or an image.
use eframe::egui::{self, RichText};
use studyfrog_md::blocks::{Link, Span};

use crate::msg::{Msg, MsgEditor};
use crate::typo::{self, Tier};
use crate::view::preview_rich as rich;

/// The size of a heading: levels 1 and 2 in the heading tier, the others in the body tier.
/// Headings of levels 1 and 2 are in the heading tier, the others in the body tier (strong), so a document
/// keeps to the four sizes of the type scale (`typo`).
fn heading_size(ui: &egui::Ui, level: u8) -> f32 {
    typo::size(
        ui,
        if level <= 2 {
            Tier::Heading
        } else {
            Tier::Body
        },
    )
}

/// The size of a paragraph's or heading's text.
fn text_size(ui: &egui::Ui, heading: Option<u8>) -> f32 {
    heading.map_or_else(|| typo::body_size(ui), |l| heading_size(ui, l))
}

/// One span as styled text: its size, weight, slant, decoration, code face and colour.
fn styled(ui: &egui::Ui, span: &Span, heading: Option<u8>) -> RichText {
    let base_size = text_size(ui, heading);
    let size = if span.style.bold && heading.is_none() {
        base_size * 1.05
    } else {
        base_size
    };
    let mut text = typo::prose(ui, &span.text, size);
    if heading.is_some() {
        text = text.strong();
    }
    let s = span.style;
    if s.bold {
        text = text.strong();
    }
    if s.italic {
        text = text.italics();
    }
    if s.strike {
        text = text.strikethrough();
    }
    if s.code {
        text = text.code();
    }
    if s.underline {
        text = text.underline();
    }
    if let Some(hue) = s.color {
        text = text.color(rich::hue_color_in(ui, hue));
    }
    text
}

/// One paragraph or heading: spans flow and wrap across the full available container width (STORY-0250).
pub(in crate::view) fn spans_line(
    ui: &mut egui::Ui,
    spans: &[Span],
    heading: Option<u8>,
    out: &mut Vec<Msg>,
) {
    let line = typo::line_height(text_size(ui, heading));
    // The row height is taken when the wrapping layout starts, so it is set on a scope around it: then the first
    // line of a paragraph is exactly as tall as the others.
    ui.spacing_mut().interact_size.y = line;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(ui.available_width());
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.spacing_mut().item_spacing.x = 0.0;
        for span in spans {
            let text = styled(ui, span, heading);
            match &span.link {
                Some(Link::Wiki(target)) => {
                    if ui
                        .link(text)
                        .on_hover_text(format!("Open \"{target}\""))
                        .clicked()
                    {
                        out.push(Msg::Editor(MsgEditor::OpenLink(target.clone())));
                    }
                }
                Some(Link::Url(url)) => match crate::pdf_link::pdf_target(url) {
                    Some((path, page)) => pdf_link(ui, text, (path, page), out),
                    None => {
                        ui.hyperlink_to(text, url);
                    }
                },
                Some(Link::Image(path)) => match crate::pdf_link::pdf_target(path) {
                    Some((p, page)) => {
                        let name = if span.text.is_empty() { &p } else { &span.text };
                        pdf_link(
                            ui,
                            egui::RichText::new(format!("PDF: {name}, page {}", page + 1)),
                            (p.clone(), page),
                            out,
                        );
                    }
                    None => {
                        let shown = crate::view::image::draw_image(ui, &span.text, path);
                        shown.context_menu(|ui| crate::view::image::picture_menu(ui, path, out));
                        crate::view::crop_view::crop_on(ui, path, &shown, out);
                    }
                },
                None => {
                    ui.label(text);
                }
            }
        }
    });
}

/// A link to a page of a PDF: a click pushes the message that opens the PDF at that page.
fn pdf_link(
    ui: &mut egui::Ui,
    text: egui::RichText,
    (path, page): (String, usize),
    out: &mut Vec<Msg>,
) {
    if ui
        .link(text)
        .on_hover_text(format!("Open {path}, page {}", page + 1))
        .clicked()
    {
        out.push(Msg::Pdf(crate::pdf_types::PdfMsg::Open(path, page)));
    }
}
