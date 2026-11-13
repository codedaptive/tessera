//! A fixed `SuspectFacts` for unit tests: set answers, and a log of the crate-map, definitions and imports
//! questions asked.

use super::SuspectFacts;
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct TestFacts {
    pub(super) std_method: bool,
    pub(super) definitions: usize,
    pub(super) imports: Vec<String>,
    pub(super) members: Vec<(String, String)>,
    pub(super) asked: RefCell<Vec<String>>,
}

impl SuspectFacts for TestFacts {
    fn is_std_method(&self, _: &str, _: &str) -> bool {
        self.std_method
    }
    fn cargo_crate_map(&self) -> Vec<(String, String)> {
        self.asked.borrow_mut().push("cargo".into());
        self.members.clone()
    }
    fn definitions(&self, name: &str, language: &str) -> usize {
        self.asked.borrow_mut().push(format!("defs:{language}:{name}"));
        self.definitions
    }
    fn imports(&self, file: &str) -> Vec<String> {
        self.asked.borrow_mut().push(format!("imports:{file}"));
        self.imports.clone()
    }
}

/// A Swift row from module A (`Sources/A`) to module B (`Sources/B`) at confidence 1.
pub(super) fn swift_row() -> super::CandidateRow {
    super::CandidateRow {
        caller_id: "caller".into(),
        caller_name: "call".into(),
        caller_file: "Sources/A/main.swift".into(),
        caller_language: "swift".into(),
        line: Some(10),
        ref_name: Some("f".into()),
        resolved_by: "exact-match".into(),
        confidence: 1.0,
        target_id: "target".into(),
        target_name: "f".into(),
        target_qualified_name: "T::f".into(),
        target_kind: "method".into(),
        target_file: "Sources/B/file.swift".into(),
        target_line: 4,
        target_language: "swift".into(),
    }
}
