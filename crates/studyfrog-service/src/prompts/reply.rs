//! Reading an assistant's reply to a standard prompt: the CSV it returns, its worked example, or its `PROBLEM:` line.

/// The first worked example (the first csv code block) of a prompt text.
pub fn example_of(text: &str) -> Option<String> {
    let start = text.find("```csv\n")? + "```csv\n".len();
    let end = text[start..].find("```")? + start;
    Some(text[start..end].to_owned())
}

/// The CSV in an assistant's reply: the first csv code block, or else a code block that starts with the header.
pub fn csv_of_reply(reply: &str) -> Option<String> {
    let mut rest = reply;
    while let Some(open) = rest.find("```") {
        let after = &rest[open + 3..];
        let (info, body) = after.split_once('\n')?;
        let end = body.find("```")?;
        let block = &body[..end];
        let is_csv = info.trim().eq_ignore_ascii_case("csv") || block.starts_with("stack,kind,");
        if is_csv {
            return Some(block.to_owned());
        }
        rest = &body[end + 3..];
    }
    None
}

/// Why the assistant could not do it, when it answered `PROBLEM: ...`.
pub fn problem_of_reply(reply: &str) -> Option<&str> {
    reply.trim().strip_prefix("PROBLEM:").map(str::trim)
}
