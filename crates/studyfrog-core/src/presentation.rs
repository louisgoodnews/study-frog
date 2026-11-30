//! How a deck is presented: text first (the default, the behaviour before this choice existed) or text with a
//! diagram. The choice is the user's own setting in `_stack.toml`; no code path derives it from the user
//! (STORY-0258; EPIC-082 research report, section 5). Audio is not a choice yet.

/// The presentation of a deck's cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Presentation {
    /// Text only: the behaviour of every deck before the choice existed.
    #[default]
    TextFirst,
    /// Text with a diagram. Stored and offered; the card view renders no diagram yet (see STORY-0258).
    TextDiagram,
}

/// The presentation a deck uses when its settings do not choose one.
pub fn presentation_or_default(chosen: Option<Presentation>) -> Presentation {
    chosen.unwrap_or_default()
}

/// The persisted word of a presentation (the value written to `_stack.toml`).
pub fn presentation_name(p: Presentation) -> &'static str {
    match p {
        Presentation::TextFirst => "text",
        Presentation::TextDiagram => "text-diagram",
    }
}

/// The presentation for a persisted word; `None` for an unknown word.
pub fn presentation_from_name(name: &str) -> Option<Presentation> {
    match name {
        "text" => Some(Presentation::TextFirst),
        "text-diagram" => Some(Presentation::TextDiagram),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for p in [Presentation::TextFirst, Presentation::TextDiagram] {
            assert_eq!(presentation_from_name(presentation_name(p)), Some(p));
        }
        assert_eq!(presentation_from_name("audio"), None);
    }
}
