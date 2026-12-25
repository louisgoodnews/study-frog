//! Messages about the strokes written on the open PDF.

use studyfrog_config::pdf_ink::Stroke;
use studyfrog_config::pdf_ink_pointer::PointerKind;

/// How a drag on the page is read: not at all (words are selected), as a stroke, as an eraser, or as a stroke selection marquee.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InkMode {
    /// Off: a drag selects words, as before.
    #[default]
    Off,
    /// A drag writes a stroke.
    Write,
    /// A click erases the stroke under the pointer.
    Erase,
    /// A drag draws a marquee rectangle to select strokes on the page.
    Select,
}

/// A change to the strokes of the open PDF.
#[derive(Debug, Clone, PartialEq)]
pub enum InkMsg {
    /// The strokes of a file arrived, or why they could not be read.
    Loaded(String, Result<Vec<Stroke>, String>),
    /// The strokes were written, or could not be.
    Saved(Result<(), String>),
    /// Choose a mode; choosing the current mode again turns it off.
    SetMode(InkMode),
    /// The pointer is at this point of the shown page, in points, while a drag goes on.
    Point(f32, f32),
    /// The drag ended: the points collected become a stroke.
    Finish,
    /// As `Finish`, and the stroke records the kind of pointer that drew it.
    FinishBy(PointerKind),
    /// Erase the stroke under this point of the shown page, in points.
    Erase(f32, f32),
    /// Live marquee selection preview rectangle `[x0, y0, x1, y1]` in page points.
    SelectPreview(Option<[f32; 4]>),
    /// Commit marquee selection over `[x0, y0, x1, y1]` in page points on the current page.
    SelectRect(f32, f32, f32, f32),
    /// Remove the last stroke written on the shown page.
    Undo,
    /// Remove every stroke on the shown page.
    ClearPage,
}
