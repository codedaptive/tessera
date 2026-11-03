//! Bounded direct ps metadata, never signal authority. Birth text has only ps's precision, not a creation handle.
//! Uses unsafe only for libc kill(pid, 0): an empty ps result needs kernel ESRCH corroboration, not exit-code guessing.
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::guard_registry;

pub fn guard_evidence_pid(root: &Path, pid: u32, deadline: Instant) -> Result<String, String> {
    let target = i32::try_from(pid)
        .ok()
        .filter(|pid| *pid > 0)
        .ok_or("invalid evidence pid")?;
    if Instant::now() >= deadline {
        return Err("metadata phase observation deadline exceeded".to_string());
    }
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let commands = &mut fixtures.entry(root.to_path_buf()).or_default().commands;
    commands.reserve(1);
    commands.push(
        Command::new("/bin/ps")
            .args([
                "-o",
                "ppid=",
                "-o",
                "pgid=",
                "-o",
                "stat=",
                "-o",
                "lstart=",
                "-p",
                &pid.to_string(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start metadata ps: {e}"))?,
    );
    let index = commands.len() - 1;
    let status = loop {
        match commands[index].try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            result => {
                let inspection = commands[index].id();
                let kill = commands[index].kill();
                let reaped = commands[index].try_wait();
                if matches!(reaped, Ok(Some(_))) {
                    commands.remove(index);
                }
                // An unreaped inspection stays in the fixture registry for bounded owning teardown.
                return Err(format!("metadata ps {inspection} unfinished: {result:?}; kill={kill:?}; reap={reaped:?}"));
            }
        }
    };
    let mut child = commands.remove(index);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    // ps is a direct OS program with no descendant pipe writers. Read only after its own exit, capped in bytes.
    if let Some(pipe) = child.stdout.take() {
        pipe.take(1024)
            .read_to_end(&mut stdout)
            .map_err(|e| format!("metadata stdout: {e}"))?;
    }
    if let Some(pipe) = child.stderr.take() {
        pipe.take(256)
            .read_to_end(&mut stderr)
            .map_err(|e| format!("metadata stderr: {e}"))?;
    }
    let text = String::from_utf8(stdout).map_err(|e| format!("metadata encoding: {e}"))?;
    if status.success() && !text.trim().is_empty() {
        return Ok(text.trim().to_string());
    }
    // SAFETY: positive checked pid and signal zero inspect existence only; no process is signalled.
    let returned = unsafe { libc::kill(target, 0) };
    let errno = if returned == -1 {
        std::io::Error::last_os_error().raw_os_error()
    } else {
        None
    };
    if text.trim().is_empty() && status.code() == Some(1) && errno == Some(libc::ESRCH) {
        return Ok(format!("absent errno={}", libc::ESRCH));
    }
    Err(format!(
        "metadata ps status={status}; kernel={returned} errno={errno:?}; stderr={}",
        String::from_utf8_lossy(&stderr)
            .chars()
            .take(120)
            .collect::<String>()
    ))
}
