//! The vault resources of the MCP server (STORY-0118): the summary, a stack and an item with its
//! schedule. Read-only.

mod item;
mod stack;
mod summary;

use crate::mcp_vault::VaultCtx;
use studyfrog_agent::mcp_types::{McpRegistry, McpResourceTemplate, register_resource};

pub(crate) use item::find_item;
pub(crate) use stack::find_stack;

use item::read_item;
use stack::read_stack;
use summary::read_summary;

/// Register the vault resources.
pub fn register(mut reg: McpRegistry<VaultCtx>) -> McpRegistry<VaultCtx> {
    for (uri_template, name, description, mime_type, read) in [
        (
            "studyfrog://vault/summary",
            "Vault summary",
            "The vault's name, its stacks with item, due and new counts, items by kind, the due count and the streak.",
            "application/json",
            read_summary as studyfrog_agent::mcp_types::McpReadFn<VaultCtx>,
        ),
        (
            "studyfrog://stacks/{stack}",
            "Stack",
            "A stack by id, folder (%2F for /) or title: settings, familiarity and its items.",
            "application/json",
            read_stack,
        ),
        (
            "studyfrog://items/{id}",
            "Item",
            "An item by id or key: its Markdown file, then its FSRS or SM-2 schedule in every stack as JSON.",
            "text/markdown",
            read_item,
        ),
    ] {
        reg = register_resource(
            reg,
            McpResourceTemplate {
                uri_template,
                name,
                description,
                mime_type,
                read,
            },
        );
    }
    reg
}
