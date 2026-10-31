//! Taking the server lock.

use super::{write_exclusive_temp, LockAcquire, ServerLock};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// Creates `pid_file` holding `lock`'s record, in one atomic step, as the fork's `tryAcquireDaemonLock`: the
/// record is written to a private temp file and hard-linked into place. `link` fails if the target exists, so
/// whoever links first holds the lock, and a reader never sees an empty lock file (it could take that for a
/// dead holder's and remove the winner's lock). A filesystem without hard links (FAT, some network mounts)
/// gets an exclusive create instead, with the record written in a second step. An existing lock gives
/// `Taken` with what it holds. `Err` is a failure to write at all.
pub fn acquire_server_lock(pid_file: &Path, lock: &ServerLock) -> std::io::Result<LockAcquire> {
    let text = lock.encode();
    let tmp = write_exclusive_temp(pid_file, &text)?;
    let linked = std::fs::hard_link(&tmp, pid_file);
    let _ = std::fs::remove_file(&tmp);
    let acquired = match linked {
        Ok(()) => true,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => false,
        Err(_) => create_exclusively(pid_file, &text)?,
    };
    if acquired {
        return Ok(LockAcquire::Acquired);
    }
    let contents = std::fs::read_to_string(pid_file).ok();
    Ok(LockAcquire::Taken {
        existing: contents.as_deref().and_then(ServerLock::decode),
        contents,
    })
}

/// The no-hard-links path: an exclusive create, then the record. False when the file already exists.
fn create_exclusively(pid_file: &Path, text: &str) -> std::io::Result<bool> {
    let opened = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(pid_file);
    match opened {
        Ok(mut file) => file.write_all(text.as_bytes()).map(|_| true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}
