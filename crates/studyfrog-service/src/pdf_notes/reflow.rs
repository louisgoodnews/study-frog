//! Reflows the text of a PDF page: broken lines become paragraphs, structure is left alone.

/// True for a line that starts a Markdown block (heading, list, quote, table, fence or numbered item).
fn is_block(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with('#')
        || t.starts_with("- ")
        || t.starts_with("* ")
        || t.starts_with('|')
        || t.starts_with("```")
        || t.starts_with("> ")
        || t.split_once(". ")
            .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Join the lines of one paragraph: a hyphen at the end of a line joins the word when the next line
/// goes on in lower case; otherwise lines are joined with a space.
fn join_lines(lines: &[&str]) -> String {
    let mut out = String::new();
    for line in lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        let hyphenated = out.ends_with('-') && line.chars().next().is_some_and(char::is_lowercase);
        if hyphenated {
            out.pop();
        } else if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(line);
    }
    out
}

/// Make running text out of text that was broken into lines by the page: paragraphs stay apart,
/// lines of a paragraph are joined, and headings, lists, quotes and tables are left alone.
pub fn reflow(text: &str) -> String {
    let normal = text.replace("\r\n", "\n");
    let paragraphs: Vec<String> = normal
        .split("\n\n")
        .map(|p| p.lines().collect::<Vec<_>>())
        .filter(|lines| lines.iter().any(|l| !l.trim().is_empty()))
        .map(|lines| {
            if lines.iter().any(|l| is_block(l)) {
                lines.join("\n")
            } else {
                join_lines(&lines)
            }
        })
        .collect();
    paragraphs.join("\n\n")
}
