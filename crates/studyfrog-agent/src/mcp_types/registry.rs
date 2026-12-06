//! The registry: everything a server offers, and the functions that add to it without duplicates.

use super::{McpPrompt, McpResourceTemplate, McpTool};

/// Everything a server offers.
#[derive(Debug, Clone)]
pub struct McpRegistry<C> {
    /// The server's name, for `initialize`.
    pub name: &'static str,
    /// The server's version, for `initialize`.
    pub version: &'static str,
    /// The tools.
    pub tools: Vec<McpTool<C>>,
    /// The resources.
    pub resources: Vec<McpResourceTemplate<C>>,
    /// The prompts.
    pub prompts: Vec<McpPrompt<C>>,
}

/// An empty registry for a server of this name and version.
pub fn registry_new<C>(name: &'static str, version: &'static str) -> McpRegistry<C> {
    McpRegistry {
        name,
        version,
        tools: Vec::new(),
        resources: Vec::new(),
        prompts: Vec::new(),
    }
}

/// The registry with this tool added (a tool of the same name is replaced).
pub fn register_tool<C>(mut reg: McpRegistry<C>, tool: McpTool<C>) -> McpRegistry<C> {
    reg.tools.retain(|t| t.name != tool.name);
    reg.tools.push(tool);
    reg
}

/// The registry with this resource added (one of the same address pattern is replaced).
pub fn register_resource<C>(
    mut reg: McpRegistry<C>,
    resource: McpResourceTemplate<C>,
) -> McpRegistry<C> {
    reg.resources
        .retain(|r| r.uri_template != resource.uri_template);
    reg.resources.push(resource);
    reg
}

/// The registry with this prompt added (one of the same name is replaced).
pub fn register_prompt<C>(mut reg: McpRegistry<C>, prompt: McpPrompt<C>) -> McpRegistry<C> {
    reg.prompts.retain(|p| p.name != prompt.name);
    reg.prompts.push(prompt);
    reg
}
