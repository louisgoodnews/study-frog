//! Helpers for pipeline stages: sorting items and running a closure stage over them.

use crate::ast::Expr;
use crate::env::{env_define, new_child_env};
use crate::error::RuntimeError;
use crate::eval_expr::EvalContext;
use crate::val::{ScriptItem, Val};

/// Sort items in place by `field` (`familiarity`, `due` or `title`), reversed when `descending`.
pub(crate) fn sort_items(items: &mut [ScriptItem], field: &str, descending: bool) {
    items.sort_by(|a, b| {
        let ord = match field {
            "familiarity" => a
                .familiarity
                .partial_cmp(&b.familiarity)
                .unwrap_or(std::cmp::Ordering::Equal),
            "due" | "due_day" => a.due_day.cmp(&b.due_day),
            "title" => a.title.cmp(&b.title),
            _ => std::cmp::Ordering::Equal,
        };
        if descending { ord.reverse() } else { ord }
    });
}

/// Run a closure stage body once per item, binding the item to the closure's first parameter.
pub(crate) fn execute_pipe_closure(
    closure_expr: &Expr,
    items: &mut [ScriptItem],
    ctx: &mut EvalContext<'_>,
) -> Result<(), RuntimeError> {
    let Expr::Closure { params, body, .. } = closure_expr else {
        return Ok(());
    };
    let param_name = params.first().cloned().unwrap_or_else(|| "it".into());

    for it in items {
        let mut child_env = new_child_env(ctx.env.clone());
        env_define(&mut child_env, &param_name, Val::Item(it.clone()));

        let mut child_ctx = EvalContext {
            env: &mut child_env,
            logs: ctx.logs,
            now_ms: ctx.now_ms,
            fuel: ctx.fuel,
        };

        for stmt in body {
            crate::eval::eval_stmt(stmt, &mut child_ctx, Some(it))?;
        }
        ctx.fuel = child_ctx.fuel;
    }
    Ok(())
}
