//! `SearchWriter` as the builder's `SearchSink`.

use std::path::Path;

use super::search_writer::SearchWriter;
use crate::shared::Node;
use crate::sync::SearchSink;

/// The sync lane calls the sidecar through `SearchSink`; each call is the writer's method of the same name, `stamp`
/// and `stamped` included (the trait's defaults keep no stamp).
impl SearchSink for SearchWriter {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        SearchWriter::rebuild(self, nodes)
    }

    fn begin(&mut self) -> Result<(), String> {
        SearchWriter::begin(self)
    }

    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        SearchWriter::replace_file(self, path, nodes)
    }

    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        SearchWriter::remove_file(self, path)
    }

    fn commit(&mut self) -> Result<(), String> {
        SearchWriter::commit(self)
    }

    fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        SearchWriter::discard(self, db_path)
    }

    fn stamp(&mut self, revision: u64) -> Result<(), String> {
        SearchWriter::stamp(self, revision)
    }

    fn stamped(&mut self) -> Result<Option<u64>, String> {
        SearchWriter::stamped(self)
    }
}
