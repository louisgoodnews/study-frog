//! Literal values and operator kinds of the FrogScript AST.

/// Literal values in FrogScript.
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    /// Integer number.
    Int(i64),
    /// Floating point number.
    Float(f64),
    /// Duration in seconds.
    DurationSecs(i64),
    /// Quoted text string.
    Str(String),
    /// Formatted interpolated string.
    FormatStr(String),
    /// Boolean value.
    Bool(bool),
    /// Null / None value.
    Null,
    /// Wildcard `*`.
    Wildcard,
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// Addition `+`
    Add,
    /// Subtraction `-`
    Sub,
    /// Multiplication `*`
    Mul,
    /// Division `/`
    Div,
    /// Modulo `%`
    Mod,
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
    /// Logical conjunction `and`
    And,
    /// Logical disjunction `or`
    Or,
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    /// Arithmetic negation `-`
    Neg,
    /// Logical inversion `not`
    Not,
}
