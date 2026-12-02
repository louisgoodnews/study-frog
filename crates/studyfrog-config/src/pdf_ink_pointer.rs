//! The kind of pointer that drew a stroke (STORY-0266, DEC-0007, DEC-0010). Recorded in the ink file as
//! `pointer = "touch"`; a stroke written before the field existed has none.

/// What drew a stroke. `Pen` is reserved for a pen path (DEC-0010); no input path produces it in v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerKind {
    /// A mouse button.
    Mouse,
    /// A finger on a touch screen.
    Touch,
    /// A pen or stylus. Not produced by any input path in v1.
    Pen,
}

/// The names of the kinds, as they are written in the ink file, in the order of [`PointerKind`].
pub const POINTER_KINDS: [&str; 3] = ["mouse", "touch", "pen"];

/// The name a kind is written under in the ink file.
pub fn pointer_name(kind: PointerKind) -> &'static str {
    match kind {
        PointerKind::Mouse => POINTER_KINDS[0],
        PointerKind::Touch => POINTER_KINDS[1],
        PointerKind::Pen => POINTER_KINDS[2],
    }
}

/// The kind with this name, or `None` for any other text.
pub fn parse_pointer(name: &str) -> Option<PointerKind> {
    match name {
        "mouse" => Some(PointerKind::Mouse),
        "touch" => Some(PointerKind::Touch),
        "pen" => Some(PointerKind::Pen),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_round_trips_through_its_name() {
        for kind in [PointerKind::Mouse, PointerKind::Touch, PointerKind::Pen] {
            assert_eq!(parse_pointer(pointer_name(kind)), Some(kind));
        }
        assert_eq!(parse_pointer("Touch"), None);
    }
}
