use super::rg_bytes::rg_bytes;
use super::trim_js_whitespace::trim_js_whitespace;
use super::{hit_text, match_column, GrepError, RawHit};
use serde_json::Value;
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{ChildStdout, Command, Stdio};

/// Port of grep-core.ts `runRgBatch`: stream matches, drain stderr concurrently, and count unreadable paths.
pub(crate) fn run_rg_batch(
    rg: &str,
    cwd: &Path,
    args: &[String],
    paths: &[String],
    mut on_hit: impl FnMut(RawHit),
) -> Result<usize, GrepError> {
    let mut child = Command::new(rg)
        .args(args)
        .arg("--")
        .args(paths)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => GrepError::RgMissing(format!(
                "ripgrep not found (\"{rg}\") — install rg or set CODEGRAPH_RG to its path"
            )),
            _ => GrepError::Failed(error.to_string()),
        })?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let drain = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut stderr) = stderr {
            stderr.read_to_end(&mut bytes)?;
        }
        Ok::<_, std::io::Error>(bytes)
    });
    // A callback panic must not leave rg running or its stderr reader detached.
    let output = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let stdout =
            stdout.ok_or_else(|| GrepError::Failed("ripgrep stdout unavailable".into()))?;
        read_output(stdout, paths, &mut on_hit)
    }));
    if !matches!(&output, Ok(Ok(_))) {
        let _ = child.kill();
    }
    let status = child.wait();
    let stderr = drain.join();
    let searches = match output {
        Ok(result) => result?,
        Err(panic) => std::panic::resume_unwind(panic),
    };
    let status = status.map_err(|error| GrepError::Failed(error.to_string()))?;
    let stderr = stderr
        .map_err(|_| GrepError::Failed("ripgrep stderr reader panicked".into()))?
        .map_err(|error| GrepError::Failed(error.to_string()))?;
    if matches!(status.code(), Some(0 | 1)) || (status.code() == Some(2) && searches.is_some()) {
        return Ok(paths.len().saturating_sub(searches.unwrap_or(paths.len())));
    }
    Err(exit_error(status.code(), &stderr))
}

fn exit_error(code: Option<i32>, stderr: &[u8]) -> GrepError {
    let stderr = String::from_utf8_lossy(stderr);
    let message = trim_js_whitespace(stderr.strip_prefix("rg: ").unwrap_or(&stderr));
    let message = if message.is_empty() {
        format!(
            "rg exited with code {}",
            code.map_or("null".into(), |code| code.to_string())
        )
    } else {
        message.to_owned()
    };
    let lower = message.to_lowercase();
    if code == Some(2) && (lower.contains("regex") || lower.contains("pattern")) {
        return GrepError::Pattern(message);
    }
    GrepError::Failed(format!("ripgrep failed: {message}"))
}

fn read_output(
    stdout: ChildStdout,
    paths: &[String],
    on_hit: &mut impl FnMut(RawHit),
) -> Result<Option<usize>, GrepError> {
    let batch: HashSet<_> = paths.iter().map(String::as_str).collect();
    let mut reader = BufReader::new(stdout);
    let mut bytes = Vec::new();
    let mut searches = None;
    loop {
        bytes.clear();
        if reader
            .read_until(b'\n', &mut bytes)
            .map_err(|error| GrepError::Failed(error.to_string()))?
            == 0
        {
            break;
        }
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        }
        if bytes.is_empty() {
            continue;
        }
        let line = String::from_utf8_lossy(&bytes);
        let message: Value = serde_json::from_str(&line).map_err(|_| output_error(&line))?;
        if !message.is_object() && !message.is_array() {
            return Err(output_error(&line));
        }
        let data = &message["data"];
        match message["type"].as_str() {
            Some("summary") => {
                searches = data["stats"]["searches"]
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
            }
            Some("match") => {
                let path = String::from_utf8_lossy(&rg_bytes(&data["path"]).unwrap_or_default())
                    .into_owned();
                if !batch.contains(path.as_str()) {
                    continue;
                }
                let line = data["line_number"]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| GrepError::Failed("invalid ripgrep match line number".into()))?;
                let (text, cut_surrogate) = hit_text(&String::from_utf8_lossy(
                    &rg_bytes(&data["lines"]).unwrap_or_default(),
                ));
                on_hit(RawHit {
                    path,
                    line,
                    text,
                    cut_surrogate,
                    column: match_column(&data["lines"], &data["submatches"]),
                });
            }
            _ => {}
        }
    }
    Ok(searches)
}

fn output_error(line: &str) -> GrepError {
    let mut units: Vec<_> = line.encode_utf16().take(80).collect();
    let trailing = units
        .last()
        .copied()
        .filter(|unit| (0xd800..=0xdbff).contains(unit));
    if trailing.is_some() {
        units.pop();
    }
    let mut quoted = Value::String(String::from_utf16_lossy(&units)).to_string();
    if let Some(unit) = trailing {
        quoted.pop();
        quoted.push_str(&format!("\\u{unit:04x}\""));
    }
    GrepError::Failed(format!(
        "ripgrep printed output that is not its JSON: {quoted}"
    ))
}
