//! Parts of the preview beyond paragraphs and lists: tables, the table of contents, headings that can be scrolled to,
//! and the colours of coloured text.

use eframe::egui;
use studyfrog_md::blocks::plain_text;
use studyfrog_md::hue::Hue;

use crate::theme::{look_of, palette_of};
use crate::theme_hue::hue_color;

mod code;
mod heading;
mod table;

pub use code::code;
pub use heading::{heading, toc};
pub use table::table;

/// A heading for the table of contents: level and text.
pub type Heading = (u8, String);

/// The colour of a text hue in the theme `ui` is drawn in.
pub fn hue_color_in(ui: &egui::Ui, hue: Hue) -> egui::Color32 {
    let look = look_of(ui.ctx());
    hue_color(
        hue,
        ui.visuals().dark_mode,
        look.high_contrast,
        &palette_of(ui),
    )
}

/// The headings of the document, in order, for `[TOC]`.
pub fn headings(blocks: &[studyfrog_md::blocks::Block]) -> Vec<Heading> {
    use studyfrog_md::blocks::Block;
    let mut out = Vec::new();
    for b in blocks {
        match b {
            Block::Heading { level, spans } => out.push((*level, plain_text(spans))),
            Block::Quote(inner) => out.extend(headings(inner)),
            _ => {}
        }
    }
    out
}
