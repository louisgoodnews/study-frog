use super::*;

pub(super) struct TempDir(pub(super) PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn source_example_path() -> PathBuf {
    PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default())
        .join("../../examples/pdf-export/complete-note.md")
}

pub(super) fn create_temp_vault(label: &str) -> (TempDir, VaultSession) {
    let dir =
        std::env::temp_dir().join(format!("studyfrog-pdf-docs-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (TempDir(dir), s)
}

pub(super) fn write_file(root: &Path, rel: &str, content: &[u8]) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&path, content).unwrap();
}

pub(super) fn extract_full_text(pdf_bytes: &[u8]) -> String {
    let pages = pdf_all_text(&Arc::new(pdf_bytes.to_vec())).unwrap();
    pages
        .into_iter()
        .map(|p| p.text)
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn verify_headings(extracted: &str) {
    const HEADINGS: &[&str] = &[
        "Complete PDF Export Showcase",
        "Typography and Text Styling",
        "The Six Print-Safe Palette Hues",
        "Headings and Document Structure",
        "Major Subsection",
        "Minor Technical Detail",
        "Lists and Task Tracking",
        "Blockquotes and Citations",
        "Tables with Column Alignment",
        "Syntax-Highlighted Code Blocks",
        "Links and Cross References",
        "Image Attachments",
    ];
    for h in HEADINGS {
        assert!(extracted.contains(h), "Missing heading '{h}'");
    }
}

pub(super) fn verify_styles_and_lists(extracted: &str) {
    const PHRASES: &[&str] = &[
        "Bold typography",
        "Italic styling",
        "Underlined text passages",
        "Red text",
        "Orange text",
        "Green text",
        "Blue text",
        "Purple text",
        "Grey text",
        "Fundamental concept of memory consolidation",
        "Sequential Numbered Steps",
        "Establish foundational vault taxonomy",
        "Conduct comprehensive end-of-term knowledge review",
    ];
    for p in PHRASES {
        assert!(extracted.contains(p), "Missing phrase '{p}'");
    }
}

pub(super) fn verify_content_blocks(extracted: &str) {
    const TOKENS: &[&str] = &[
        "Active recall and spaced repetition",
        "Principles of Human Memory",
        "Molecular Genetics",
        "Discrete Structures",
        "Quantum Mechanics",
        "Cognitive Science",
        "92.4%",
        "Urgent",
        "compute_stability",
        "spaced_intervals",
        "StudyFrog Source Repository",
        "Cognitive Architecture Overview",
    ];
    for t in TOKENS {
        assert!(extracted.contains(t), "Missing token '{t}'");
    }
    assert!(
        extracted.contains("Cellular Biology Overview Diagram"),
        "Missing picture caption in extracted text"
    );
}

pub(super) fn verify_outlines(pdf_bytes: &[u8]) {
    let info = pdf_info(&Arc::new(pdf_bytes.to_vec())).unwrap();
    assert!(info.page_count >= 2, "Expected multiple pages with cover");
    assert!(
        info.outline
            .iter()
            .any(|e| e.title == "Typography and Text Styling"),
        "Outline should contain main headings"
    );
    assert!(
        info.outline.iter().any(|e| e.title == "Major Subsection"),
        "Outline should contain subsection headings"
    );
}
