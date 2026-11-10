//! Starting the machine server as a detached process.
//!
//! Uses `unsafe` once: `pre_exec` to call `setsid` in the child, since std has no way to start a process in a
//! session of its own.

use ::server_core::serve_env::{DAEMON_INTERNAL_ENV, HOST_PPID_ENV};
use crate::daemon::ServerPaths;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

/// Starts this binary as the machine server of `paths`' state dir (`serve --mcp` with
/// `CODEGRAPH_DAEMON_INTERNAL=1`), detached as the fork's `spawnDetachedDaemon` does: a session of its own
/// (`setsid`, so no signal to the launcher's terminal or process group reaches it), stdin closed, stdout and
/// stderr appended to `<state>/server.log` (discarded when the log cannot be opened), its working directory
/// the state dir (it pins no project's directory), and the host pid removed from its environment (the server
/// has no host). Nothing waits for it to start: it arbitrates the lock itself, so racing launchers may each
/// start one and the losers exit. A thread waits for its exit, so a server that exits while this launcher
/// still runs is reaped at once rather than left a zombie, which a pid probe would take for a live server.
pub fn spawn_detached_server(paths: &ServerPaths) -> std::io::Result<()> {
    // The binary's real path, not the link it may have been invoked through: on macOS `current_exe` names the
    // link, and a server started as `tessera-botLink serve --mcp` would run `botlink` instead of `serve`.
    let exe = std::env::current_exe()?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&paths.log_file);
    let (out, err) = match log.and_then(|f| f.try_clone().map(|g| (f, g))) {
        Ok((f, g)) => (Stdio::from(f), Stdio::from(g)),
        Err(_) => (Stdio::null(), Stdio::null()),
    };
    let mut command = Command::new(exe);
    command
        .args(["serve", "--mcp"])
        .current_dir(&paths.state_dir)
        .env(DAEMON_INTERNAL_ENV, "1")
        .env_remove(HOST_PPID_ENV)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err);
    // SAFETY: the closure runs in the child between fork and exec and calls only `setsid`, which is
    // async-signal-safe.
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
