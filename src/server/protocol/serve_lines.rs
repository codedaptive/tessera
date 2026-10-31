//! A session served over a line stream: stdio for `serve --mcp`.

use super::Session;
use std::io::{BufRead, Write};

/// Answers each line of `input` with `session.handle_line`, writing each reply plus a newline to `output` and
/// flushing it at once (the client waits for it). Requests are answered one at a time, in order. A line that
/// is not UTF-8 is decoded with replacement characters, as the fork's line reader does, so it gets a parse
/// error and the session goes on. Returns `Ok` at the end of `input` (the client closed stdin, which ends the
/// session) and the first read or write error otherwise.
pub fn serve_lines(
    session: &Session,
    mut input: impl BufRead,
    mut output: impl Write,
) -> std::io::Result<()> {
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        if input.read_until(b'\n', &mut bytes)? == 0 {
            return Ok(());
        }
        if let Some(reply) = session.handle_line(&String::from_utf8_lossy(&bytes)) {
            output.write_all(reply.as_bytes())?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
}
