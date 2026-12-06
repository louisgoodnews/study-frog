//! The Model Context Protocol server as plain data (STORY-0117): tools, resource templates and
//! prompts are records holding function pointers, and a registry is a record of lists. Adding one is
//! adding an entry; nothing here is a trait object. `C` is whatever the functions need to work with
//! (the open vault, for the application).

mod policy;
mod prompt;
mod registry;

pub use policy::{McpPolicy, tool_allowed, tool_permitted};
pub use prompt::{McpPrompt, McpPromptArgument, McpPromptFn, McpPromptMessage};
pub use registry::{McpRegistry, register_prompt, register_resource, register_tool, registry_new};

use serde_json::Value;

/// The protocol version the server speaks.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// JSON-RPC: the text was not JSON.
pub const PARSE_ERROR: i64 = -32700;
/// JSON-RPC: the JSON was not a request.
pub const INVALID_REQUEST: i64 = -32600;
/// JSON-RPC: no such method.
pub const METHOD_NOT_FOUND: i64 = -32601;
/// JSON-RPC: the parameters do not fit the method.
pub const INVALID_PARAMS: i64 = -32602;
/// JSON-RPC: the server failed.
pub const INTERNAL_ERROR: i64 = -32603;

/// Why a call failed, as a JSON-RPC error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpError {
    /// The JSON-RPC error code.
    pub code: i64,
    /// What went wrong, in a sentence.
    pub message: String,
}

/// What a tool says about itself, so a client can decide whether to ask before calling it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpToolAnnotations {
    /// A name for people.
    pub title: &'static str,
    /// The tool changes nothing.
    pub read_only_hint: bool,
    /// The tool may delete or overwrite.
    pub destructive_hint: bool,
    /// Calling it again with the same arguments changes nothing more.
    pub idempotent_hint: bool,
    /// The tool reaches beyond the vault (the network, say).
    pub open_world_hint: bool,
}

/// The text a tool returns, and whether it is an error the model should see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpContent {
    /// The answer.
    pub text: String,
    /// The call failed in a way the model can react to.
    pub is_error: bool,
}

/// Runs a tool with its arguments.
pub type McpToolFn<C> = fn(&mut C, &Value) -> Result<McpContent, McpError>;

/// Reads a resource: the address that was asked for and its `{name}` parts as (name, value).
pub type McpReadFn<C> =
    fn(&mut C, &str, &[(String, String)]) -> Result<McpResourceContent, McpError>;

/// A function the model can call.
#[derive(Debug, Clone, Copy)]
pub struct McpTool<C> {
    /// Unique name.
    pub name: &'static str,
    /// What it does.
    pub description: &'static str,
    /// The JSON Schema of its arguments, as JSON text.
    pub input_schema: &'static str,
    /// What it says about itself.
    pub annotations: McpToolAnnotations,
    /// Without permission to write, the tool still runs but only stages its change for the user.
    pub staged: bool,
    /// Run it with the arguments.
    pub call: McpToolFn<C>,
}

/// What a resource holds when it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpResourceContent {
    /// The address that was read.
    pub uri: String,
    /// `text/markdown`, `application/json`, ...
    pub mime_type: &'static str,
    /// The text.
    pub text: String,
    /// Further parts of the same resource (the schedule as JSON next to the Markdown, say).
    pub more: Vec<McpResourceContent>,
}

/// Something the model can read, at an address with `{name}` parts such as `studyfrog://items/{id}`;
/// an address without parts is a single fixed resource.
#[derive(Debug, Clone, Copy)]
pub struct McpResourceTemplate<C> {
    /// The address pattern.
    pub uri_template: &'static str,
    /// A name for people.
    pub name: &'static str,
    /// What is behind it.
    pub description: &'static str,
    /// The kind of text it holds.
    pub mime_type: &'static str,
    /// Read it; the parts of the address that matched `{name}` are passed as (name, value).
    pub read: McpReadFn<C>,
}

/// An error with a code and a sentence.
pub fn mcp_error(code: i64, message: impl Into<String>) -> McpError {
    McpError {
        code,
        message: message.into(),
    }
}
