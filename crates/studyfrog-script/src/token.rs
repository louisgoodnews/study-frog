//! Token definitions and classifications for FrogScript lexical analysis.

use crate::error::Span;

/// Distinct syntactic tokens produced by the FrogScript lexer.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Keywords
    /// `from`
    From,
    /// `stack`
    Stack,
    /// `where`
    Where,
    /// `type`
    Type,
    /// `set`
    Set,
    /// `tag`
    Tag,
    /// `untag`
    Untag,
    /// `sort`
    Sort,
    /// `limit`
    Limit,
    /// `select`
    Select,
    /// `export`
    Export,
    /// `if`
    If,
    /// `elif`
    Elif,
    /// `else`
    Else,
    /// `for`
    For,
    /// `in`
    In,
    /// `def`
    Def,
    /// `return`
    Return,
    /// `and`
    And,
    /// `or`
    Or,
    /// `not`
    Not,
    /// `true`
    True,
    /// `false`
    False,
    /// `null` / `None`
    Null,

    // Literals
    /// Integer number literal.
    Int(i64),
    /// Floating point number literal.
    Float(f64),
    /// Duration literal normalized to seconds (e.g. 10m -> 600).
    DurationSecs(i64),
    /// Quoted string literal.
    Str(String),
    /// Formatted interpolated string (`f"..."`).
    FormatStr(String),
    /// Variable or function identifier.
    Ident(String),

    // Symbols & Operators
    /// Pipeline operator `|`
    Pipe,
    /// Closure arrow `->`
    Arrow,
    /// Semicolon `;`
    Semicolon,
    /// Comma `,`
    Comma,
    /// Colon `:`
    Colon,
    /// Dot `.`
    Dot,
    /// Assignment `=`
    Assign,
    /// Equal `==`
    Eq,
    /// Not equal `!=`
    NotEq,
    /// Less than `<`
    Lt,
    /// Less than or equal `<=`
    LtEq,
    /// Greater than `>`
    Gt,
    /// Greater than or equal `>=`
    GtEq,
    /// Plus `+`
    Plus,
    /// Minus `-`
    Minus,
    /// Asterisk `*` (multiplication or wildcard)
    Star,
    /// Slash `/`
    Slash,
    /// Percent `%`
    Percent,

    // Brackets
    /// Left parenthesis `(`
    LParen,
    /// Right parenthesis `)`
    RParen,
    /// Left square bracket `[`
    LBracket,
    /// Right square bracket `]`
    RBracket,
    /// Left curly brace `{`
    LBrace,
    /// Right curly brace `}`
    RBrace,

    // Layout
    /// Significant statement newline.
    Newline,
    /// End of file token.
    Eof,
}

/// A token bundled with its source code span.
#[derive(Debug, Clone, PartialEq)]
pub struct SpannedToken {
    /// Token kind.
    pub token: Token,
    /// Source span.
    pub span: Span,
}

pub use crate::token_keyword::lookup_keyword;
