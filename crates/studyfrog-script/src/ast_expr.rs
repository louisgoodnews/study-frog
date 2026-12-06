//! Expression and pipeline-stage nodes of the FrogScript AST.

use crate::ast::Stmt;
use crate::ast_ops::{BinOp, Literal, UnOp};
use crate::error::Span;

/// An expression producing a value.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Literal constant value.
    Literal(Literal, Span),
    /// Identifier reference.
    Ident(String, Span),
    /// Binary arithmetic, comparison, or logical operation.
    Binary {
        /// Operator.
        op: BinOp,
        /// Left-hand operand.
        left: Box<Expr>,
        /// Right-hand operand.
        right: Box<Expr>,
        /// Source location span.
        span: Span,
    },
    /// Unary operation (negation, logical not).
    Unary {
        /// Operator.
        op: UnOp,
        /// Target expression.
        expr: Box<Expr>,
        /// Source location span.
        span: Span,
    },
    /// Pipeline stream transformation (`source | stage1 | stage2`).
    Pipeline {
        /// Initial source collection or value.
        source: Box<Expr>,
        /// Chained pipeline transformation stages.
        stages: Vec<PipeStage>,
        /// Source location span.
        span: Span,
    },
    /// `from stack ...` or `from vault` query expression.
    From {
        /// Target stack name or wildcard, or None for whole vault.
        target: Option<Box<Expr>>,
        /// Source location span.
        span: Span,
    },
    /// Closure expression (`{ item -> action }` or multi-line block).
    Closure {
        /// Parameter names.
        params: Vec<String>,
        /// Body statements or expressions.
        body: Vec<Stmt>,
        /// Source location span.
        span: Span,
    },
    /// Function or method invocation (`func(a, b)`).
    Call {
        /// Callee expression.
        callee: Box<Expr>,
        /// Argument expressions.
        args: Vec<Expr>,
        /// Source location span.
        span: Span,
    },
    /// Field or property access (`obj.field`).
    FieldAccess {
        /// Target object expression.
        target: Box<Expr>,
        /// Field identifier.
        field: String,
        /// Source location span.
        span: Span,
    },
    /// List literal `[a, b, c]`.
    List(Vec<Expr>, Span),
    /// Map / dictionary literal `{k: v}`.
    Dict(Vec<(Expr, Expr)>, Span),
}

/// Individual stages in a pipeline expression (`| ...`).
#[derive(Debug, Clone, PartialEq)]
pub enum PipeStage {
    /// Filtering stage `where <condition>`.
    Where(Expr),
    /// Field mutation stage `set <field> <value>`.
    Set {
        /// Field name to mutate.
        field: String,
        /// New value expression.
        value: Expr,
    },
    /// Tag addition `tag <tag_name>`.
    Tag(Expr),
    /// Tag removal `untag <tag_name>`.
    Untag(Expr),
    /// Sort ordering `sort <field> [asc|desc]`.
    Sort {
        /// Field to sort by.
        field: String,
        /// True if descending sort order.
        descending: bool,
    },
    /// Result limit `limit <count>`.
    Limit(Expr),
    /// Field projection `select a, b, c`.
    Select(Vec<String>),
    /// Export operation `export <kind> <path>`.
    Export {
        /// Target export format / entity kind.
        kind: String,
        /// File destination path expression.
        path: Expr,
    },
    /// Direct closure applied to piped items `{ x -> ... }`.
    Closure(Expr),
    /// Custom function pipe stage `| my_func(...)`.
    Custom(Expr),
}
