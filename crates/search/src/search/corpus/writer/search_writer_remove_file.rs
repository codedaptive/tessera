//! `SearchWriter::remove_file`.

use super::batch_op::BatchOp;
use super::search_writer::SearchWriter;

impl SearchWriter {
    /// Inside a batch: the file at `path` is no longer indexed. The call is held and `commit` replays it
    /// (`replay_batch`), retiring the file's live nodes (`retire_docs`); a failure there surfaces at `commit`.
    pub fn remove_file(&mut self, path: &str) -> Result<(), String> {
        if self.batch.is_none() {
            return Err("search sidecar: remove_file outside begin/commit".to_string());
        }
        self.pending.push(BatchOp::Remove {
            path: path.to_string(),
        });
        Ok(())
    }
}
