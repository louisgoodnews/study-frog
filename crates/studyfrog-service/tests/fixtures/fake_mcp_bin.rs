//! The fake MCP server as a program for the studyfrog-service tests.
#[path = "fake_mcp.rs"]
mod fake_mcp;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    fake_mcp::run(&args)
}
