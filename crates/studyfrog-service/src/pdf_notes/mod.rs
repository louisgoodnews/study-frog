//! Notes made from PDF text: the text of pages or a selection becomes a Markdown note in a stack,
//! with a `source` key that leads back to the page.

mod item;
mod note;
mod read;
mod reflow;
mod source;

pub use self::item::{ItemRequest, item_from_pdf};
pub use self::note::{MAX_NOTE_PAGES, NoteRequest, note_from_pdf};
pub use self::reflow::reflow;
pub use self::source::source_of;
