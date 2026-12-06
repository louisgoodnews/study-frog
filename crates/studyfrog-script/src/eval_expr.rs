//! Expression evaluation for FrogScript.

use crate::ast::{Expr, Literal};
use crate::env::{Env, env_get};
use crate::error::RuntimeError;
use crate::eval_ops::{eval_binary, eval_call, eval_unary};
use crate::log_stream::LogBuffer;
use crate::val::{ScriptItem, Val, get_item_field};

/// Runtime context holding variable environment, logs, and current time.
pub struct EvalContext<'a> {
    /// Active variable scope.
    pub env: &'a mut Env,
    /// Destination log buffer for stdout and stderr.
    pub logs: &'a mut LogBuffer,
    /// Current system time in epoch milliseconds.
    pub now_ms: i64,
    /// Remaining execution steps before fuel exhaustion.
    pub fuel: usize,
}

/// Consume one step of execution fuel, returning an error if exhausted.
pub fn consume_fuel(ctx: &mut EvalContext<'_>) -> Result<(), RuntimeError> {
    if ctx.fuel == 0 {
        return Err(RuntimeError::OutOfFuel { steps: 50_000 });
    }
    ctx.fuel -= 1;
    Ok(())
}

/// Evaluate an AST expression producing a dynamic runtime value.
pub fn eval_expr(
    expr: &Expr,
    ctx: &mut EvalContext<'_>,
    current_item: Option<&ScriptItem>,
) -> Result<Val, RuntimeError> {
    consume_fuel(ctx)?;
    match expr {
        Expr::Literal(lit, _) => Ok(eval_literal(lit)),
        Expr::Ident(name, _) => eval_ident(name, ctx, current_item),
        Expr::Binary {
            op, left, right, ..
        } => eval_binary(*op, left, right, ctx, current_item),
        Expr::Unary { op, expr, .. } => eval_unary(*op, expr, ctx, current_item),
        Expr::Call { callee, args, .. } => eval_call(callee, args, ctx, current_item),
        Expr::FieldAccess { target, field, .. } => {
            let obj = eval_expr(target, ctx, current_item)?;
            match obj {
                Val::Item(it) => {
                    get_item_field(&it, field).ok_or_else(|| RuntimeError::TypeError {
                        message: format!("item has no property '{field}'"),
                    })
                }
                Val::Dict(d) => Ok(d.get(field).cloned().unwrap_or(Val::Null)),
                other => Err(RuntimeError::TypeError {
                    message: format!("cannot access property '{field}' on type '{}'", other),
                }),
            }
        }
        Expr::List(items, _) => {
            let mut vals = Vec::new();
            for it in items {
                vals.push(eval_expr(it, ctx, current_item)?);
            }
            Ok(Val::List(vals))
        }
        Expr::Dict(pairs, _) => {
            let mut map = std::collections::HashMap::new();
            for (k, v) in pairs {
                let k_val = eval_expr(k, ctx, current_item)?;
                let v_val = eval_expr(v, ctx, current_item)?;
                map.insert(k_val.to_string(), v_val);
            }
            Ok(Val::Dict(map))
        }
        Expr::Pipeline { source, stages, .. } => {
            crate::eval_pipe::eval_pipeline(source, stages, ctx, current_item)
        }
        Expr::From { target, .. } => crate::eval_pipe::eval_from(target.as_deref(), ctx),
        Expr::Closure { params, .. } => {
            // Evaluates to a callable closure reference (represented in Val)
            Ok(Val::NativeFn(format!("closure_{}", params.join(","))))
        }
    }
}

/// Turn a literal in the source into its runtime value.
fn eval_literal(lit: &Literal) -> Val {
    match lit {
        Literal::Int(n) => Val::Int(*n),
        Literal::Float(f) => Val::Float(*f),
        Literal::DurationSecs(s) => Val::DurationSecs(*s),
        Literal::Str(s) => Val::Str(s.clone()),
        Literal::FormatStr(s) => Val::Str(s.clone()),
        Literal::Bool(b) => Val::Bool(*b),
        Literal::Null => Val::Null,
        Literal::Wildcard => Val::Str("*".into()),
    }
}

/// Look up a name in the environment, then as a property of the current item.
fn eval_ident(
    name: &str,
    ctx: &mut EvalContext<'_>,
    current_item: Option<&ScriptItem>,
) -> Result<Val, RuntimeError> {
    if let Some(val) = env_get(ctx.env, name) {
        return Ok(val);
    }
    // Check if current item exposes this as property
    if let Some(it) = current_item
        && let Some(field_val) = get_item_field(it, name)
    {
        return Ok(field_val);
    }
    Err(RuntimeError::UndefinedVariable {
        name: name.to_string(),
    })
}
