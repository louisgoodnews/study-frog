//! Parsing of primary expressions: literals, names, `from` queries, and bracketed or braced forms.

use crate::ast::{Expr, Literal};
use crate::error::ParseError;
use crate::parser_state::{
    ParserState, advance, current_span, expect, peek, unexpected_token_error,
};
use crate::primary_parser::parse_closure;
use crate::token::Token;

/// Parse one primary expression: a literal, a name, a `from` query, or a parenthesised, list or closure form.
pub(crate) fn parse_primary(
    p: &mut ParserState<'_>,
    parse_expr_fn: fn(&mut ParserState<'_>) -> Result<Expr, ParseError>,
) -> Result<Expr, ParseError> {
    let span = current_span(p);
    match peek(p) {
        Token::From => {
            advance(p);
            let target = if matches!(peek(p), Token::Stack) {
                advance(p);
                Some(Box::new(parse_primary(p, parse_expr_fn)?))
            } else if matches!(peek(p), Token::Ident(id) if id == "vault") {
                advance(p);
                None
            } else {
                Some(Box::new(parse_primary(p, parse_expr_fn)?))
            };
            Ok(Expr::From { target, span })
        }
        Token::Int(n) => {
            let n = *n;
            advance(p);
            Ok(Expr::Literal(Literal::Int(n), span))
        }
        Token::Float(f) => {
            let f = *f;
            advance(p);
            Ok(Expr::Literal(Literal::Float(f), span))
        }
        Token::DurationSecs(s) => {
            let s = *s;
            advance(p);
            Ok(Expr::Literal(Literal::DurationSecs(s), span))
        }
        Token::Str(s) => {
            let s = s.clone();
            advance(p);
            Ok(Expr::Literal(Literal::Str(s), span))
        }
        Token::FormatStr(s) => {
            let s = s.clone();
            advance(p);
            Ok(Expr::Literal(Literal::FormatStr(s), span))
        }
        Token::True => {
            advance(p);
            Ok(Expr::Literal(Literal::Bool(true), span))
        }
        Token::False => {
            advance(p);
            Ok(Expr::Literal(Literal::Bool(false), span))
        }
        Token::Null => {
            advance(p);
            Ok(Expr::Literal(Literal::Null, span))
        }
        Token::Star => {
            advance(p);
            Ok(Expr::Literal(Literal::Wildcard, span))
        }
        Token::Ident(name) => {
            let name = name.clone();
            advance(p);
            Ok(Expr::Ident(name, span))
        }
        Token::Type => {
            advance(p);
            Ok(Expr::Ident("type".into(), span))
        }
        Token::Tag => {
            advance(p);
            Ok(Expr::Ident("tag".into(), span))
        }
        Token::Stack => {
            advance(p);
            Ok(Expr::Ident("stack".into(), span))
        }
        Token::Set => {
            advance(p);
            Ok(Expr::Ident("set".into(), span))
        }
        Token::LParen => {
            advance(p);
            let inner = parse_expr_fn(p)?;
            expect(p, &Token::RParen, "closing ')'")?;
            Ok(inner)
        }
        Token::LBracket => {
            advance(p);
            let mut items = Vec::new();
            if !matches!(peek(p), Token::RBracket) {
                items.push(parse_expr_fn(p)?);
                while matches!(peek(p), Token::Comma) {
                    advance(p);
                    if matches!(peek(p), Token::RBracket) {
                        break;
                    }
                    items.push(parse_expr_fn(p)?);
                }
            }
            expect(p, &Token::RBracket, "closing ']'")?;
            Ok(Expr::List(items, span))
        }
        Token::LBrace => parse_closure(p, parse_expr_fn),
        _ => Err(unexpected_token_error(p)),
    }
}
