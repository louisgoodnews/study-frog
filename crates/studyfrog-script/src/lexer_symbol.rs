//! Symbol matching for FrogScript: two-character operators and single punctuation tokens.

use crate::error::{LexError, SourcePos};
use crate::token::Token;

/// Match the operator or punctuation token at `i`, returning it and its length in bytes.
pub(crate) fn match_symbol(
    bytes: &[u8],
    i: usize,
    len: usize,
    pos: SourcePos,
) -> Result<(Token, usize), LexError> {
    let b = bytes[i];
    let next = if i + 1 < len {
        Some(bytes[i + 1])
    } else {
        None
    };

    if b == b'-' && next == Some(b'>') {
        return Ok((Token::Arrow, 2));
    }
    if b == b'=' && next == Some(b'=') {
        return Ok((Token::Eq, 2));
    }
    if b == b'!' && next == Some(b'=') {
        return Ok((Token::NotEq, 2));
    }
    if b == b'<' && next == Some(b'=') {
        return Ok((Token::LtEq, 2));
    }
    if b == b'>' && next == Some(b'=') {
        return Ok((Token::GtEq, 2));
    }

    let tok = match b {
        b'|' => Token::Pipe,
        b';' => Token::Semicolon,
        b',' => Token::Comma,
        b':' => Token::Colon,
        b'.' => Token::Dot,
        b'=' => Token::Assign,
        b'<' => Token::Lt,
        b'>' => Token::Gt,
        b'+' => Token::Plus,
        b'-' => Token::Minus,
        b'*' => Token::Star,
        b'/' => Token::Slash,
        b'%' => Token::Percent,
        b'(' => Token::LParen,
        b')' => Token::RParen,
        b'[' => Token::LBracket,
        b']' => Token::RBracket,
        b'{' => Token::LBrace,
        b'}' => Token::RBrace,
        ch => {
            return Err(LexError::UnexpectedChar {
                ch: ch as char,
                pos,
            });
        }
    };
    Ok((tok, 1))
}
