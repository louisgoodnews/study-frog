//! Part 08 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 08).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-agent-mcp-approve-allow", "Allow this call", "ui-agent"),
    entry(
        "ui-agent-mcp-approve-allow-hint",
        "Lets this call run once.",
        "ui-agent",
    ),
    entry("ui-agent-mcp-approve-deny", "Do not allow", "ui-agent"),
    entry(
        "ui-agent-mcp-approve-deny-hint",
        "Refuses this request.",
        "ui-agent",
    ),
    entry(
        "ui-agent-mcp-runs",
        "runs { $command } { $args }",
        "ui-agent",
    ),
    entry(
        "ui-agent-mcp-discovered",
        "{ $info }: { $tools } tools, { $resources } resources, { $prompts } prompts",
        "ui-agent",
    ),
    entry("ui-agent-mcp-badge-readonly", "read-only", "ui-agent"),
    entry("ui-agent-mcp-badge-delete", "may delete", "ui-agent"),
    entry("ui-agent-mcp-badge-changes", "changes things", "ui-agent"),
    entry("ui-agent-mcp-resource", "Resource: { $name }", "ui-agent"),
    entry("ui-agent-mcp-prompt", "Prompt: { $name }", "ui-agent"),
    entry(
        "ui-agent-mcp-trust",
        "Run read-only tools of { $name } without asking",
        "ui-agent",
    ),
    entry(
        "ui-agent-mcp-allow",
        "Allow sending text to { $host }",
        "ui-agent",
    ),
    entry("ui-agent-mcp-discover", "Discover { $name }", "ui-agent"),
    entry(
        "ui-agent-mcp-discover-hint",
        "Looks for more items like this.",
        "ui-agent",
    ),
    entry(
        "ui-agent-mcp-remove-hint",
        "Removes this server from the list; it can be added again.",
        "ui-agent",
    ),
    entry(
        "ui-agent-mcp-servers-heading",
        "Tool servers (MCP)",
        "ui-agent",
    ),
    entry(
        "ui-agent-mcp-servers-intro",
        "Let the assistant use tools of other MCP servers, such as a literature search or a citation manager. A tool that may change something always asks you first.",
        "ui-agent",
    ),
    entry("ui-agent-mcp-new-heading", "New tool server", "ui-agent"),
    entry("ui-agent-mcp-new-name", "Server name", "ui-agent"),
    entry("ui-agent-mcp-new-name-hint", "e.g. zotero", "ui-agent"),
    entry("ui-agent-mcp-new-line", "Program or address", "ui-agent"),
    entry(
        "ui-agent-mcp-new-line-hint",
        "a program such as npx -y some-mcp-server, or an http:// address",
        "ui-agent",
    ),
    entry("ui-agent-mcp-new-add", "Add tool server", "ui-agent"),
    entry(
        "ui-agent-mcp-new-add-hint",
        "Adds a tool server the assistant can use.",
        "ui-agent",
    ),
];
