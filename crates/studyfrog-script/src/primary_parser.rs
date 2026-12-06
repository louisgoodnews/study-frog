//! Parsing of postfix expressions (calls, field access) and closures.

use crate::ast::{Expr, Stmt};
use crate::error::ParseError;
use crate::parser_state::{ParserState, advance, current_span, expect, expect_ident, peek};
use crate::primary_atoms::parse_primary;
use crate::token::Token;

/// Parse primary expressions and postfix operations (calls, field access).
pub fn parse_postfix(
    p: &mut ParserState<'_>,
    parse_expr_fn: fn(&mut ParserState<'_>) -> Result<Expr, ParseError>,
) -> Result<Expr, ParseError> {
    let mut target = parse_primary(p, parse_expr_fn)?;
    loop {
        if matches!(peek(p), Token::LParen) {
            advance(p);
            let mut args = Vec::new();
            if !matches!(peek(p), Token::RParen) {
                args.push(parse_expr_fn(p)?);
                while matches!(peek(p), Token::Comma) {
                    advance(p);
                    if matches!(peek(p), Token::RParen) {
                        break;
                    }
                    args.push(parse_expr_fn(p)?);
                }
            }
            let end = expect(p, &Token::RParen, "closing ')'")?.span;
            target = Expr::Call {
                callee: Box::new(target),
                args,
                span: end,
            };
        } else if matches!(peek(p), Token::Dot) {
            advance(p);
            let (field, span) = expect_ident(p)?;
            target = Expr::FieldAccess {
                target: Box::new(target),
                field,
                span,
            };
        } else if matches!(peek(p), Token::Str(_) | Token::FormatStr(_)) {
            let arg = parse_primary(p, parse_expr_fn)?;
            let span = current_span(p);
            target = Expr::Call {
                callee: Box::new(target),
                args: vec![arg],
                span,
            };
        } else {
            break;
        }
    }
    Ok(target)
}

/// Parse a closure `{ body }`, `{ x -> body }` or `{ (a, b) -> body }`; a bare name in braces is `it`.
pub(crate) fn parse_closure(
    p: &mut ParserState<'_>,
    parse_expr_fn: fn(&mut ParserState<'_>) -> Result<Expr, ParseError>,
) -> Result<Expr, ParseError> {
    let span = current_span(p);
    expect(p, &Token::LBrace, "opening '{'")?;
    while matches!(peek(p), Token::Newline) {
        advance(p);
    }

    let mut params = Vec::new();
    if matches!(peek(p), Token::LParen) {
        advance(p);
        let (first, _) = expect_ident(p)?;
        params.push(first);
        while matches!(peek(p), Token::Comma) {
            advance(p);
            let (next, _) = expect_ident(p)?;
            params.push(next);
        }
        expect(p, &Token::RParen, "closing ')'")?;
        expect(p, &Token::Arrow, "closure '->'")?;
    } else if let Token::Ident(name) = peek(p) {
        let name = name.clone();
        advance(p);
        if matches!(peek(p), Token::Arrow) {
            advance(p);
            params.push(name);
        } else {
            let id_expr = Expr::Ident(name, span);
            let mut stmts = vec![Stmt::Expr(id_expr)];
            finish_closure_body(p, &mut stmts, parse_expr_fn)?;
            return Ok(Expr::Closure {
                params: vec!["it".into()],
                body: stmts,
                span,
            });
        }
    }

    let mut body = Vec::new();
    finish_closure_body(p, &mut body, parse_expr_fn)?;
    Ok(Expr::Closure { params, body, span })
}

/// Parse statements up to the closing `}` and consume it.
fn finish_closure_body(
    p: &mut ParserState<'_>,
    body: &mut Vec<Stmt>,
    _parse_expr_fn: fn(&mut ParserState<'_>) -> Result<Expr, ParseError>,
) -> Result<(), ParseError> {
    while !matches!(peek(p), Token::RBrace | Token::Eof) {
        while matches!(peek(p), Token::Newline | Token::Semicolon) {
            advance(p);
        }
        if matches!(peek(p), Token::RBrace | Token::Eof) {
            break;
        }
        let stmt = crate::parser::parse_stmt(p)?;
        body.push(stmt);
        while matches!(peek(p), Token::Newline | Token::Semicolon) {
            advance(p);
        }
    }
    expect(p, &Token::RBrace, "closing '}'")?;
    Ok(())
}
