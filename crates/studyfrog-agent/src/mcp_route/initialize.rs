//! The `initialize` handshake: the protocol version, the capabilities and the server identity.

use serde_json::{Value, json};

use crate::mcp_types::{McpRegistry, PROTOCOL_VERSION};

/// Answer `initialize` with the protocol version, the capabilities and the server name and version.
pub(super) fn initialize<C>(reg: &McpRegistry<C>) -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {
            "tools": {"listChanged": false},
            "resources": {"subscribe": false, "listChanged": false},
            "prompts": {"listChanged": false},
        },
        "serverInfo": {"name": reg.name, "version": reg.version},
    })
}
