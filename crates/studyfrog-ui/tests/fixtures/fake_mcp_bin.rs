//! The fake MCP server as a program for the studyfrog-ui tests. The server itself is shared with the
//! studyfrog-service tests.
#[path = "../../../studyfrog-service/tests/fixtures/fake_mcp.rs"]
mod fake_mcp;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    fake_mcp::run(&args)
}
