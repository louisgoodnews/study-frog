//! Talking to an external MCP server for the assistant (STORY-0121): a program started with its
//! standard input and output as the channel, or a Streamable HTTP endpoint reached through the
//! application's transport. Each discovery or tool call opens its own short session.

mod http;
mod server;
mod stdio;

pub use http::http_request;
pub use server::{ANSWER_TIMEOUT, Ask, call_server_tool, discover_server, discover_with};
pub use stdio::{StdioLink, stdio_close, stdio_open, stdio_request};
