#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The assistant's MCP client against fake local servers: a shell script over standard input and
//! output, StudyFrog's own router in-process, and an HTTP endpoint answering with server-sent events.

use serde_json::{Value, json};
use std::time::Duration;
use studyfrog_agent::mcp_client::{McpServer, McpTransport};
use studyfrog_agent::mcp_route::handle_message;
use studyfrog_agent::mcp_types::{
    McpContent, McpError, McpPolicy, McpTool, McpToolAnnotations, register_tool, registry_new,
};
use studyfrog_agent::provider::{HttpRequest, HttpResponse};
use studyfrog_service::mcp_client_io::{
    call_server_tool, discover_server, discover_with, stdio_close, stdio_open, stdio_request,
};

mod server;
mod sse_server;

use server::*;
