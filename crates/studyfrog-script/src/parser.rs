//! Main statement and program parsing for FrogScript.

use crate::ast::{Program, Stmt};
use crate::error::ParseError;
use crate::expr_parser::parse_expr;
use crate::parser_control::{parse_for, parse_if};
use crate::parser_state::{
    ParserState, advance, current_span, expect, expect_ident, is_at_end, new_state, peek,
    skip_separators,
};
use crate::token::{SpannedToken, Token};

/// Parses a token stream into an AST Program.
pub fn parse(tokens: &[SpannedToken]) -> Result<Program, ParseError> {
    let mut state = new_state(tokens);
    parse_program(&mut state)
}

/// Parse every statement of the token stream, separated by newlines or semicolons.
fn parse_program(p: &mut ParserState<'_>) -> Result<Program, ParseError> {
    let mut statements = Vec::new();
    skip_separators(p);

    while !is_at_end(p) {
        let stmt = parse_stmt(p)?;
        statements.push(stmt);
        skip_separators(p);
    }

    Ok(Program { statements })
}

/// Parse one statement: a control-flow keyword, an assignment, or an expression.
pub(crate) fn parse_stmt(p: &mut ParserState<'_>) -> Result<Stmt, ParseError> {
    match peek(p) {
        Token::If => parse_if(p),
        Token::For => parse_for(p),
        Token::Def => parse_def(p),
        Token::Return => parse_return(p),
        Token::Ident(_) if matches!(crate::parser_state::peek_next(p), Token::Assign) => {
            let (target, span) = expect_ident(p)?;
            expect(p, &Token::Assign, "=")?;
            let value = parse_expr(p)?;
            Ok(Stmt::Assign {
                target,
                value,
                span,
            })
        }
        _ => {
            let expr = parse_expr(p)?;
            Ok(Stmt::Expr(expr))
        }
    }
}

/// Parse a `def name(params)` function definition and its body.
fn parse_def(p: &mut ParserState<'_>) -> Result<Stmt, ParseError> {
    let span = current_span(p);
    expect(p, &Token::Def, "def")?;
    let (name, _) = expect_ident(p)?;
    expect(p, &Token::LParen, "(")?;
    let mut params = Vec::new();
    if !matches!(peek(p), Token::RParen) {
        let (first, _) = expect_ident(p)?;
        params.push(first);
        while matches!(peek(p), Token::Comma) {
            advance(p);
            if matches!(peek(p), Token::RParen) {
                break;
            }
            let (next, _) = expect_ident(p)?;
            params.push(next);
        }
    }
    expect(p, &Token::RParen, ")")?;
    if matches!(peek(p), Token::Colon) {
        advance(p);
    }
    let body = parse_block(p)?;

    Ok(Stmt::Def {
        name,
        params,
        body,
        span,
    })
}

/// Parse a `return` statement with an optional value.
fn parse_return(p: &mut ParserState<'_>) -> Result<Stmt, ParseError> {
    let span = current_span(p);
    expect(p, &Token::Return, "return")?;
    let value = if matches!(
        peek(p),
        Token::Newline | Token::Semicolon | Token::Eof | Token::RBrace
    ) {
        None
    } else {
        Some(parse_expr(p)?)
    };
    Ok(Stmt::Return { value, span })
}

/// Parse a braced block of statements, or a single statement when no brace follows.
pub(crate) fn parse_block(p: &mut ParserState<'_>) -> Result<Vec<Stmt>, ParseError> {
    skip_separators(p);
    if matches!(peek(p), Token::LBrace) {
        advance(p);
        let mut stmts = Vec::new();
        while !matches!(peek(p), Token::RBrace | Token::Eof) {
            skip_separators(p);
            if matches!(peek(p), Token::RBrace | Token::Eof) {
                break;
            }
            stmts.push(parse_stmt(p)?);
            skip_separators(p);
        }
        expect(p, &Token::RBrace, "}")?;
        Ok(stmts)
    } else {
        // Single statement body
        let stmt = parse_stmt(p)?;
        Ok(vec![stmt])
    }
}
