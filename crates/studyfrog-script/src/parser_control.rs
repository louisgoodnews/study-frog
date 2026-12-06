//! Control-flow statement parsing for FrogScript: `if` / `elif` / `else` and `for` loops.

use crate::ast::Stmt;
use crate::error::ParseError;
use crate::expr_parser::parse_expr;
use crate::parser::parse_block;
use crate::parser_state::{ParserState, advance, current_span, expect, expect_ident, peek};
use crate::token::Token;

/// Parse an `if` statement with any number of `elif` branches and an optional `else`.
pub(crate) fn parse_if(p: &mut ParserState<'_>) -> Result<Stmt, ParseError> {
    let span = current_span(p);
    expect(p, &Token::If, "if")?;
    let condition = parse_expr(p)?;
    if matches!(peek(p), Token::Colon) {
        advance(p);
    }
    let then_body = parse_block(p)?;

    let mut elif_branches = Vec::new();
    while matches!(peek(p), Token::Elif) {
        advance(p);
        let elif_cond = parse_expr(p)?;
        if matches!(peek(p), Token::Colon) {
            advance(p);
        }
        let elif_body = parse_block(p)?;
        elif_branches.push((elif_cond, elif_body));
    }

    let mut else_body = None;
    if matches!(peek(p), Token::Else) {
        advance(p);
        if matches!(peek(p), Token::Colon) {
            advance(p);
        }
        else_body = Some(parse_block(p)?);
    }

    Ok(Stmt::If {
        condition,
        then_body,
        elif_branches,
        else_body,
        span,
    })
}

/// Parse a `for item[, index] in iterable` loop and its body.
pub(crate) fn parse_for(p: &mut ParserState<'_>) -> Result<Stmt, ParseError> {
    let span = current_span(p);
    expect(p, &Token::For, "for")?;
    let (item_var, _) = expect_ident(p)?;
    let mut index_var = None;
    if matches!(peek(p), Token::Comma) {
        advance(p);
        let (idx, _) = expect_ident(p)?;
        index_var = Some(idx);
    }
    expect(p, &Token::In, "in")?;
    let iter = parse_expr(p)?;
    if matches!(peek(p), Token::Colon) {
        advance(p);
    }
    let body = parse_block(p)?;

    Ok(Stmt::For {
        item_var,
        index_var,
        iter,
        body,
        span,
    })
}
