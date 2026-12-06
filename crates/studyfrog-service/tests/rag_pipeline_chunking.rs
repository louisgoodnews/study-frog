//! Markdown chunking for RAG notes: empty, small, multi-paragraph and oversized notes (TASK-0276).

use studyfrog_service::rag_pipeline::{chunk_markdown_note, estimate_token_count};

#[test]
fn markdown_chunking_empty_and_small() {
    assert!(chunk_markdown_note("", 250).is_empty());
    assert!(chunk_markdown_note("   \n\n   ", 250).is_empty());

    let small = "# Header\n\nParagraph text here.";
    let chunks = chunk_markdown_note(small, 250);
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0], small);
}

#[test]
fn markdown_chunking_multiple_paragraphs() {
    let p1 = "First paragraph with some words for chunk testing.";
    let p2 = "Second paragraph with more words for chunk testing.";
    let p3 = "Third paragraph with extra details for chunk testing.";
    let note = format!("{p1}\n\n{p2}\n\n{p3}");

    let chunks = chunk_markdown_note(&note, 15);
    assert!(chunks.len() >= 2);
    for chunk in &chunks {
        assert!(estimate_token_count(chunk) <= 15);
    }
}

#[test]
fn markdown_chunking_oversized_paragraph() {
    let long_line = "word ".repeat(50);
    let chunks = chunk_markdown_note(&long_line, 10);
    assert!(chunks.len() > 1);
    for chunk in &chunks {
        assert!(estimate_token_count(chunk) <= 10);
    }
}
