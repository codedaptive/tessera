//! `SearchWriter::remove_file`.

use super::retire_docs::retire_docs;
use super::search_writer::SearchWriter;

impl SearchWriter {
    /// Inside a batch: the file at `path` is no longer indexed. Its live nodes are retired (`retire_docs`). An error
    /// rolls the whole batch back.
    pub fn remove_file(&mut self, path: &str) -> Result<(), String> {
        let (Some(handles), Some(meta)) = (self.handles.as_ref(), self.batch.as_mut()) else {
            return Err("search sidecar: remove_file outside begin/commit".to_string());
        };
        let result = retire_docs(handles, meta, path, &[]);
        if result.is_err() {
            self.abort_batch();
        }
        result
    }
}
