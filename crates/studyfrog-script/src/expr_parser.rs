//! Recursive descent expression and pipeline parsing for FrogScript.

use crate::ast::{BinOp, Expr};
use crate::error::ParseError;
use crate::expr_parser_binary::parse_equality;
use crate::parser_state::{ParserState, advance, current_span, peek};
use crate::pipe_parser::parse_pipe_stage;
use crate::primary_parser::parse_closure;
use crate::token::Token;

/// Parse any top-level expression (including pipelines).
pub fn parse_expr(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    parse_pipeline(p)
}

/// Parse a logical-or expression, optionally followed by `|` pipeline stages.
fn parse_pipeline(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    let start_span = current_span(p);
    let mut left = parse_logical_or(p)?;

    if matches!(peek(p), Token::Pipe) {
        let mut stages = Vec::new();
        while matches!(peek(p), Token::Pipe) {
            advance(p);
            while matches!(peek(p), Token::Newline) {
                advance(p);
            }
            let stage = parse_pipe_stage(p, parse_logical_or, |p| parse_closure(p, parse_expr))?;
            stages.push(stage);
        }
        left = Expr::Pipeline {
            source: Box::new(left),
            stages,
            span: start_span,
        };
    }
    Ok(left)
}

/// Parse `or` expressions, folding left to right.
pub(crate) fn parse_logical_or(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    let mut left = parse_logical_and(p)?;
    while matches!(peek(p), Token::Or) {
        advance(p);
        let right = parse_logical_and(p)?;
        let span = current_span(p);
        left = Expr::Binary {
            op: BinOp::Or,
            left: Box::new(left),
            right: Box::new(right),
            span,
        };
    }
    Ok(left)
}

/// Parse `and` expressions, folding left to right.
fn parse_logical_and(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    let mut left = parse_equality(p)?;
    while matches!(peek(p), Token::And) {
        advance(p);
        let right = parse_equality(p)?;
        let span = current_span(p);
        left = Expr::Binary {
            op: BinOp::And,
            left: Box::new(left),
            right: Box::new(right),
            span,
        };
    }
    Ok(left)
}
