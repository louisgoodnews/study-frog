//! What the server lets through without asking: which tools may be listed and called.

use super::{McpTool, McpToolAnnotations};

/// What the server lets through without asking: changes and deletions are off unless allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct McpPolicy {
    /// Tools that change the vault may be called.
    pub allow_write: bool,
    /// Tools that may delete or overwrite may be called (needs `allow_write` too).
    pub allow_destructive: bool,
}

/// Whether the policy lets a tool with these annotations be listed and called.
pub fn tool_allowed(policy: &McpPolicy, a: &McpToolAnnotations) -> bool {
    a.read_only_hint || (policy.allow_write && (!a.destructive_hint || policy.allow_destructive))
}

/// Whether the policy lets this tool be listed and called: a staging tool always may, since it
/// changes nothing until the user applies what it staged.
pub fn tool_permitted<C>(policy: &McpPolicy, tool: &McpTool<C>) -> bool {
    tool.staged || tool_allowed(policy, &tool.annotations)
}
