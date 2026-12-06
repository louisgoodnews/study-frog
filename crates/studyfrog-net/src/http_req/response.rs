//! The response side of the local HTTP listener: the reason phrases it sends and the one-shot response writer.

use std::io::{self, Write};

/// The reason phrase of the statuses this listener sends.
pub fn status_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        431 => "Request Header Fields Too Large",
        501 => "Not Implemented",
        505 => "HTTP Version Not Supported",
        _ => "Error",
    }
}

/// Write a whole response and close the exchange; `extra` are more header lines (`Name: value`).
pub fn write_response(
    out: &mut impl Write,
    status: u16,
    content_type: &str,
    extra: &[String],
    body: &str,
) -> io::Result<()> {
    write!(out, "HTTP/1.1 {status} {}\r\n", status_text(status))?;
    if !body.is_empty() {
        write!(out, "Content-Type: {content_type}\r\n")?;
    }
    write!(
        out,
        "Content-Length: {}\r\nConnection: close\r\n",
        body.len()
    )?;
    write!(
        out,
        "Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n"
    )?;
    for h in extra {
        write!(out, "{h}\r\n")?;
    }
    write!(out, "\r\n{body}")?;
    out.flush()
}
