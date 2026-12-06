//! Delimiter sniffing: which separator a text uses, from a `#separator` comment or its first row.

/// The delimiter a text uses: a `#separator` comment wins, then the first row's most common
/// separator, then `preferred`, then tab.
pub(super) fn sniff_delimiter(text: &str, preferred: Option<char>) -> char {
    const SEPS: [(&str, char); 6] = [
        ("separator:tab", '\t'),
        ("separator:\\t", '\t'),
        ("separator:comma", ','),
        ("separator:,", ','),
        ("separator:semicolon", ';'),
        ("separator:;", ';'),
    ];
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(c) = line.strip_prefix('#') {
            let l = c.to_ascii_lowercase();
            if let Some((_, ch)) = SEPS.iter().find(|(p, _)| l.contains(p)) {
                return *ch;
            }
            continue;
        }
        let (mut counts, mut in_q) = ([0usize; 3], false);
        for c in line.chars() {
            if c == '"' {
                in_q = !in_q;
            } else if !in_q {
                for (i, d) in ['\t', ',', ';'].into_iter().enumerate() {
                    counts[i] += usize::from(c == d);
                }
            }
        }
        if let Some((_, ch)) = counts
            .into_iter()
            .zip(['\t', ',', ';'])
            .find(|(n, _)| *n > 0)
        {
            return ch;
        }
        break;
    }
    preferred.unwrap_or('\t')
}
