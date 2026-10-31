//! `RecordingSearchSink`: a search sidecar that keeps the calls it gets, for tests.

use std::path::Path;

use super::{SearchSink, SinkCall};
use crate::shared::Node;

/// Records every call in `calls`, in order. With `failing` set, each call is recorded and then refused, so a test
/// can check that a sidecar failure stays a warning.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordingSearchSink {
    /// The calls received, oldest first.
    pub calls: Vec<SinkCall>,
    /// Refuse every call after recording it.
    pub failing: bool,
}

/// Records `call` in `sink`, then refuses it when `sink.failing` is set.
fn take(sink: &mut RecordingSearchSink, call: SinkCall) -> Result<(), String> {
    sink.calls.push(call);
    if sink.failing {
        Err("the recording sink was set to fail".to_string())
    } else {
        Ok(())
    }
}

fn ids(nodes: &[Node]) -> Vec<String> {
    nodes.iter().map(|n| n.id.clone()).collect()
}

impl SearchSink for RecordingSearchSink {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        take(self, SinkCall::Rebuild { node_ids: ids(nodes) })
    }

    fn begin(&mut self) -> Result<(), String> {
        take(self, SinkCall::Begin)
    }

    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        let path = path.to_string();
        take(self, SinkCall::ReplaceFile { path, node_ids: ids(nodes) })
    }

    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        take(self, SinkCall::RemoveFile { path: path.to_string() })
    }

    fn commit(&mut self) -> Result<(), String> {
        take(self, SinkCall::Commit)
    }

    fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        take(self, SinkCall::Discard { db_path: db_path.to_path_buf() })
    }
}
