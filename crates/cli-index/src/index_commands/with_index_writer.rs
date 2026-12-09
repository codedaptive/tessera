//! Short-lived writer ownership for init.

use ::host_lock::writer::read_index_identity_at_database;
use ::host_lock::writer::release_writer_lock_at_path;
use ::host_lock::writer::try_acquire_writer_lock_at_path_in;
use ::host_lock::writer::writer_lock_held_message;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;
use std::io;
use std::path::{Path, PathBuf};

/// Uses the selected database's writer-lock policy for one command and releases this process's acquired path.
/// Full rebuilds and incremental sync use the server's rebuild-fence/release sequence instead.
pub(crate) fn with_index_writer<T>(
    root: &Path, db_path: &Path, mode: &str, work: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    // The folder `database_path` chose `db_path` by, so a copied holder is judged against that folder.
    let folder = ::host_lock::writer::process_index_folder();
    let _writer = match try_acquire_writer_lock_at_path_in(root, &db_path.with_file_name(WRITER_LOCK_FILE), mode,
        folder.as_deref(), || read_index_identity_at_database(db_path))? {
        WriterAcquire::Acquired { pid_path, .. } => CommandWriter(pid_path),
        WriterAcquire::Taken { existing, pid_path } => {
            return Err(io::Error::other(writer_lock_held_message(existing.as_ref(), &pid_path)));
        }
    };
    work()
}

struct CommandWriter(PathBuf);
impl Drop for CommandWriter {
    fn drop(&mut self) { release_writer_lock_at_path(&self.0); }
}
