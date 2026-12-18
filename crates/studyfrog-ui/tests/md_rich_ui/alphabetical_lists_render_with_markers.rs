use super::*;

#[test]
pub(super) fn alphabetical_lists_render_with_markers() {
    let h = card("a. Option Alpha\nb. Option Beta\nc. Option Gamma", "x");
    assert!(h.query_by_label("a.").is_some());
    assert!(h.query_by_label("b.").is_some());
    assert!(h.query_by_label("c.").is_some());
    assert!(h.query_by_label("Option Alpha").is_some());
    assert!(h.query_by_label("Option Beta").is_some());

    let h_paren = card("(a) First choice\n(b) Second choice", "x");
    assert!(h_paren.query_by_label("(a)").is_some());
    assert!(h_paren.query_by_label("(b)").is_some());
    assert!(h_paren.query_by_label("First choice").is_some());
}

#[test]
pub(super) fn bold_text_in_cards_renders_prominently() {
    let h = card("This has **prominent bold** words.", "x");
    assert!(h.query_by_label("prominent bold").is_some());
}
