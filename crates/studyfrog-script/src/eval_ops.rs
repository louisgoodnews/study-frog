//! Operators and native calls in FrogScript expressions: binary, unary and call evaluation.

use crate::ast::{BinOp, Expr, UnOp};
use crate::error::RuntimeError;
use crate::eval_expr::{EvalContext, eval_expr};
use crate::eval_stdlib::call_native_fn;
use crate::val::{ScriptItem, Val, is_truthy};

/// Evaluate a binary operator; `and` and `or` short-circuit, the others need matching operand types.
pub(crate) fn eval_binary(
    op: BinOp,
    left_expr: &Expr,
    right_expr: &Expr,
    ctx: &mut EvalContext<'_>,
    current_item: Option<&ScriptItem>,
) -> Result<Val, RuntimeError> {
    let left = eval_expr(left_expr, ctx, current_item)?;

    // Short-circuit logical operators
    if op == BinOp::And {
        return if !is_truthy(&left) {
            Ok(Val::Bool(false))
        } else {
            let right = eval_expr(right_expr, ctx, current_item)?;
            Ok(Val::Bool(is_truthy(&right)))
        };
    }
    if op == BinOp::Or {
        return if is_truthy(&left) {
            Ok(Val::Bool(true))
        } else {
            let right = eval_expr(right_expr, ctx, current_item)?;
            Ok(Val::Bool(is_truthy(&right)))
        };
    }

    let right = eval_expr(right_expr, ctx, current_item)?;
    match (op, &left, &right) {
        (BinOp::Add, Val::Int(a), Val::Int(b)) => Ok(Val::Int(a + b)),
        (BinOp::Add, Val::Float(a), Val::Float(b)) => Ok(Val::Float(a + b)),
        (BinOp::Add, Val::Str(a), b) => Ok(Val::Str(format!("{a}{b}"))),
        (BinOp::Sub, Val::Int(a), Val::Int(b)) => Ok(Val::Int(a - b)),
        (BinOp::Sub, Val::Float(a), Val::Float(b)) => Ok(Val::Float(a - b)),
        (BinOp::Mul, Val::Int(a), Val::Int(b)) => Ok(Val::Int(a * b)),
        (BinOp::Mul, Val::Float(a), Val::Float(b)) => Ok(Val::Float(a * b)),
        (BinOp::Div, _, Val::Int(0)) => Err(RuntimeError::DivisionByZero),
        (BinOp::Div, Val::Int(a), Val::Int(b)) => Ok(Val::Int(a / b)),
        (BinOp::Div, Val::Float(a), Val::Float(b)) => {
            if *b == 0.0 {
                Err(RuntimeError::DivisionByZero)
            } else {
                Ok(Val::Float(a / b))
            }
        }
        (BinOp::Eq, a, b) => Ok(Val::Bool(a == b)),
        (BinOp::NotEq, a, b) => Ok(Val::Bool(a != b)),
        (BinOp::Lt, Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a < b)),
        (BinOp::Lt, Val::Float(a), Val::Float(b)) => Ok(Val::Bool(a < b)),
        (BinOp::Lt, Val::Float(a), Val::Int(b)) => Ok(Val::Bool(*a < *b as f64)),
        (BinOp::Lt, Val::Int(a), Val::Float(b)) => Ok(Val::Bool((*a as f64) < *b)),
        (BinOp::LtEq, Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a <= b)),
        (BinOp::LtEq, Val::Float(a), Val::Float(b)) => Ok(Val::Bool(a <= b)),
        (BinOp::Gt, Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a > b)),
        (BinOp::Gt, Val::Float(a), Val::Float(b)) => Ok(Val::Bool(a > b)),
        (BinOp::Gt, Val::Float(a), Val::Int(b)) => Ok(Val::Bool(*a > *b as f64)),
        (BinOp::Gt, Val::Int(a), Val::Float(b)) => Ok(Val::Bool((*a as f64) > *b)),
        (BinOp::GtEq, Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a >= b)),
        (BinOp::GtEq, Val::Float(a), Val::Float(b)) => Ok(Val::Bool(a >= b)),
        _ => Err(RuntimeError::TypeError {
            message: format!(
                "unsupported binary operation {:?} on {} and {}",
                op, left, right
            ),
        }),
    }
}

/// Evaluate a prefix `not` or `-` operator.
pub(crate) fn eval_unary(
    op: UnOp,
    expr: &Expr,
    ctx: &mut EvalContext<'_>,
    current_item: Option<&ScriptItem>,
) -> Result<Val, RuntimeError> {
    let val = eval_expr(expr, ctx, current_item)?;
    match (op, val) {
        (UnOp::Not, v) => Ok(Val::Bool(!is_truthy(&v))),
        (UnOp::Neg, Val::Int(n)) => Ok(Val::Int(-n)),
        (UnOp::Neg, Val::Float(f)) => Ok(Val::Float(-f)),
        _ => Err(RuntimeError::TypeError {
            message: format!("unsupported unary operation {:?}", op),
        }),
    }
}

/// Evaluate a call: a named native function, or a callable value such as a closure reference.
pub(crate) fn eval_call(
    callee: &Expr,
    args: &[Expr],
    ctx: &mut EvalContext<'_>,
    current_item: Option<&ScriptItem>,
) -> Result<Val, RuntimeError> {
    let mut evaluated_args = Vec::new();
    for a in args {
        evaluated_args.push(eval_expr(a, ctx, current_item)?);
    }

    if let Expr::Ident(func_name, _) = callee {
        return call_native_fn(
            func_name,
            &evaluated_args,
            ctx.logs,
            ctx.now_ms,
            current_item,
        );
    }
    let target = eval_expr(callee, ctx, current_item)?;
    if let Val::NativeFn(func_name) = target {
        return call_native_fn(
            &func_name,
            &evaluated_args,
            ctx.logs,
            ctx.now_ms,
            current_item,
        );
    }
    Err(RuntimeError::TypeError {
        message: format!("cannot invoke non-callable value '{}'", target),
    })
}
