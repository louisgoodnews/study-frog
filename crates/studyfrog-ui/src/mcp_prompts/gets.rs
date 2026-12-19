//! The getters of the standard prompts: one function per prompt of the library, in the order of `PROMPTS`.

use serde_json::Value;
use studyfrog_agent::mcp_types::{McpError, McpPromptMessage};
use studyfrog_service::prompts::PROMPTS;

use super::messages_of;
use crate::mcp_vault::VaultCtx;

macro_rules! prompt_fn {
    ($name:ident, $at:expr) => {
        fn $name(ctx: &mut VaultCtx, args: &Value) -> Result<Vec<McpPromptMessage>, McpError> {
            messages_of(ctx, &PROMPTS[$at], args)
        }
    };
}
prompt_fn!(p0, 0);
prompt_fn!(p1, 1);
prompt_fn!(p2, 2);
prompt_fn!(p3, 3);
prompt_fn!(p4, 4);
prompt_fn!(p5, 5);
prompt_fn!(p6, 6);
prompt_fn!(p7, 7);
prompt_fn!(p8, 8);
prompt_fn!(p9, 9);
prompt_fn!(p10, 10);
prompt_fn!(p11, 11);
prompt_fn!(p12, 12);

/// The function that writes one standard prompt's messages.
pub(super) type PromptFn = fn(&mut VaultCtx, &Value) -> Result<Vec<McpPromptMessage>, McpError>;
/// The getters of the standard prompts, in the order of `PROMPTS`.
pub(super) const GETS: [PromptFn; 13] = [p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12];
