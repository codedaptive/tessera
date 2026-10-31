//! The project writer lock, as the fork's `writer-lock`: at most one long-lived writer (the process that owns a
//! project's watcher and sync) per project, across state dirs and direct sessions. `writer.pid` (or
//! `rebuild.pid`, taken by an index rebuild) in the project's `.codegraph/` holds the writer's record, stamped
//! with its root, the identity of the index it opened and its process start time, so a record copied in with
//! another project's index, or one whose pid the OS gave to another process, is stale though its pid lives.

mod decode_writer_lock;
mod index_identity;
mod is_foreign_lock_record;
mod is_rebuild_in_progress;
mod mark_writer_ready;
mod read_index_identity;
mod read_writer_lock;
mod rebuild_lock_file;
mod release_writer_lock;
mod try_acquire_writer_lock;
mod writer_acquire;
mod writer_lock_file;
mod writer_lock_held_message;
mod writer_lock_info;
mod writer_lock_info_stamped;
mod writer_pid_path;

pub use decode_writer_lock::decode_writer_lock;
pub use index_identity::IndexIdentity;
pub use is_foreign_lock_record::is_foreign_lock_record;
pub use is_rebuild_in_progress::is_rebuild_in_progress;
pub use mark_writer_ready::mark_writer_ready;
pub use read_index_identity::read_index_identity;
pub use read_writer_lock::read_writer_lock;
pub use rebuild_lock_file::REBUILD_LOCK_FILE;
pub use release_writer_lock::release_writer_lock;
pub use try_acquire_writer_lock::try_acquire_writer_lock;
pub use writer_acquire::WriterAcquire;
pub use writer_lock_file::WRITER_LOCK_FILE;
pub use writer_lock_held_message::writer_lock_held_message;
pub use writer_lock_info::WriterLockInfo;
pub use writer_pid_path::writer_pid_path;

#[cfg(test)]
mod decode_writer_lock_tests;
#[cfg(test)]
mod index_identity_tests;
#[cfg(test)]
mod is_foreign_lock_record_tests;
#[cfg(test)]
mod is_rebuild_in_progress_tests;
#[cfg(test)]
mod mark_writer_ready_tests;
#[cfg(test)]
mod read_index_identity_tests;
#[cfg(test)]
mod read_writer_lock_tests;
#[cfg(test)]
mod rebuild_lock_file_tests;
#[cfg(test)]
mod release_writer_lock_tests;
#[cfg(test)]
mod test_project;
#[cfg(test)]
mod try_acquire_writer_lock_tests;
#[cfg(test)]
mod writer_acquire_tests;
#[cfg(test)]
mod writer_lock_file_tests;
#[cfg(test)]
mod writer_lock_held_message_tests;
#[cfg(test)]
mod writer_lock_info_stamped_tests;
#[cfg(test)]
mod writer_lock_info_tests;
#[cfg(test)]
mod writer_pid_path_tests;
