//! Abstract Syntax Tree (AST) node representations for FrogScript: programs and statements.

use crate::error::Span;

pub use crate::ast_expr::{Expr, PipeStage};
pub use crate::ast_ops::{BinOp, Literal, UnOp};

/// A complete FrogScript program consisting of sequential statements.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    /// Ordered list of top-level statements.
    pub statements: Vec<Stmt>,
}

/// A statement in FrogScript.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// Standalone expression (e.g. function call, pipeline, literal).
    Expr(Expr),
    /// Variable assignment (`x = 10` or `cards = from stack ...`).
    Assign {
        /// Assigned variable identifier.
        target: String,
        /// Evaluated value expression.
        value: Expr,
        /// Source location span.
        span: Span,
    },
    /// Conditional branching (`if ... elif ... else ...`).
    If {
        /// Primary if condition.
        condition: Expr,
        /// Executed when condition is truthy.
        then_body: Vec<Stmt>,
        /// Optional elif condition-block pairs.
        elif_branches: Vec<(Expr, Vec<Stmt>)>,
        /// Optional else fallback block.
        else_body: Option<Vec<Stmt>>,
        /// Source location span.
        span: Span,
    },
    /// For-in iteration loop.
    For {
        /// Loop item variable name.
        item_var: String,
        /// Optional index variable name.
        index_var: Option<String>,
        /// Expression evaluating to an iterable collection.
        iter: Expr,
        /// Body statements executed per item.
        body: Vec<Stmt>,
        /// Source location span.
        span: Span,
    },
    /// Custom function declaration.
    Def {
        /// Function name.
        name: String,
        /// Parameter names.
        params: Vec<String>,
        /// Body statements.
        body: Vec<Stmt>,
        /// Source location span.
        span: Span,
    },
    /// Return statement from a function or block.
    Return {
        /// Returned expression value, or None for void return.
        value: Option<Expr>,
        /// Source location span.
        span: Span,
    },
}
