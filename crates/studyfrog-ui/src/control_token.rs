//! The token that guards the loopback control listener on Windows (ADR 0017). A new random token is made
//! for every start, and a connection must send it as its first line before any request is read.

/// Random bytes behind a token.
pub const TOKEN_BYTES: usize = 32;

/// A new token: `TOKEN_BYTES` operating-system random bytes, hex-encoded (64 characters).
pub fn ephemeral_token() -> std::io::Result<String> {
    let mut bytes = [0u8; TOKEN_BYTES];
    getrandom::fill(&mut bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Whether `given` is `expected`: compared over every byte, and an empty expected token never matches.
pub fn token_matches(given: &str, expected: &str) -> bool {
    let (a, b) = (given.as_bytes(), expected.as_bytes());
    let diff = a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y));
    a.len() == b.len() && diff == 0 && !b.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_long_hex_and_fresh() {
        let (a, b) = (ephemeral_token().unwrap(), ephemeral_token().unwrap());
        assert_eq!(a.len(), TOKEN_BYTES * 2);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn only_the_whole_token_matches() {
        assert!(token_matches("abc", "abc"));
        assert!(!token_matches("abd", "abc"));
        assert!(!token_matches("ab", "abc"));
        assert!(!token_matches("", ""), "an empty token never matches");
    }
}
