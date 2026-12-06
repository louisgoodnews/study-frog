//! Binary operator levels below logical `or` and `and`: equality, comparison, arithmetic and unary.

use crate::ast::{BinOp, Expr, UnOp};
use crate::error::ParseError;
use crate::expr_parser::parse_expr;
use crate::parser_state::{ParserState, advance, current_span, peek};
use crate::primary_parser::parse_postfix;
use crate::token::Token;

/// Parse equality operators (`==`, `!=`) around relational expressions.
pub(crate) fn parse_equality(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    let mut left = parse_relational(p)?;
    while matches!(peek(p), Token::Eq | Token::NotEq) {
        let op = if matches!(peek(p), Token::Eq) {
            BinOp::Eq
        } else {
            BinOp::NotEq
        };
        advance(p);
        let right = parse_relational(p)?;
        let span = current_span(p);
        left = Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
            span,
        };
    }
    Ok(left)
}

/// Parse ordering operators (`<`, `<=`, `>`, `>=`) around additive expressions.
fn parse_relational(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    let mut left = parse_term(p)?;
    while matches!(peek(p), Token::Lt | Token::LtEq | Token::Gt | Token::GtEq) {
        let op = match peek(p) {
            Token::Lt => BinOp::Lt,
            Token::LtEq => BinOp::LtEq,
            Token::Gt => BinOp::Gt,
            _ => BinOp::GtEq,
        };
        advance(p);
        let right = parse_term(p)?;
        let span = current_span(p);
        left = Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
            span,
        };
    }
    Ok(left)
}

/// Parse addition and subtraction around multiplicative expressions.
fn parse_term(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    let mut left = parse_factor(p)?;
    while matches!(peek(p), Token::Plus | Token::Minus) {
        let op = if matches!(peek(p), Token::Plus) {
            BinOp::Add
        } else {
            BinOp::Sub
        };
        advance(p);
        let right = parse_factor(p)?;
        let span = current_span(p);
        left = Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
            span,
        };
    }
    Ok(left)
}

/// Parse multiplication, division and remainder around unary expressions.
fn parse_factor(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    let mut left = parse_unary(p)?;
    while matches!(peek(p), Token::Star | Token::Slash | Token::Percent) {
        let op = match peek(p) {
            Token::Star => BinOp::Mul,
            Token::Slash => BinOp::Div,
            _ => BinOp::Mod,
        };
        advance(p);
        let right = parse_unary(p)?;
        let span = current_span(p);
        left = Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
            span,
        };
    }
    Ok(left)
}

/// Parse prefix `!` and `-` operators, then a postfix expression.
fn parse_unary(p: &mut ParserState<'_>) -> Result<Expr, ParseError> {
    if matches!(peek(p), Token::Not) {
        advance(p);
        let span = current_span(p);
        let expr = parse_unary(p)?;
        return Ok(Expr::Unary {
            op: UnOp::Not,
            expr: Box::new(expr),
            span,
        });
    }
    if matches!(peek(p), Token::Minus) {
        advance(p);
        let span = current_span(p);
        let expr = parse_unary(p)?;
        return Ok(Expr::Unary {
            op: UnOp::Neg,
            expr: Box::new(expr),
            span,
        });
    }
    parse_postfix(p, parse_expr)
}
