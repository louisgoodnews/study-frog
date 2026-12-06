//! Keyword lookup: maps a reserved word in the source to its token.

use crate::token::Token;

/// Look up if an identifier string is a reserved keyword.
pub fn lookup_keyword(ident: &str) -> Option<Token> {
    match ident {
        "from" => Some(Token::From),
        "stack" => Some(Token::Stack),
        "where" => Some(Token::Where),
        "type" => Some(Token::Type),
        "set" => Some(Token::Set),
        "tag" => Some(Token::Tag),
        "untag" => Some(Token::Untag),
        "sort" => Some(Token::Sort),
        "limit" => Some(Token::Limit),
        "select" => Some(Token::Select),
        "export" => Some(Token::Export),
        "if" => Some(Token::If),
        "elif" => Some(Token::Elif),
        "else" => Some(Token::Else),
        "for" => Some(Token::For),
        "in" => Some(Token::In),
        "def" => Some(Token::Def),
        "return" => Some(Token::Return),
        "and" => Some(Token::And),
        "or" => Some(Token::Or),
        "not" => Some(Token::Not),
        "true" => Some(Token::True),
        "false" => Some(Token::False),
        "null" | "None" => Some(Token::Null),
        _ => None,
    }
}
