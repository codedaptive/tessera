//! Tests of `register_project_with`: real record and layer files in a temp state dir, the drop counted by a closure.

use super::root_string::root_string;
use super::{layer_path, record_path, register_project_with, ProjectKind, RegisterOptions};
use repo_state::git::temp_dir;
use std::cell::Cell;
use std::io::{self, ErrorKind};
use std::path::Path;

struct Row {
    name: &'static str,
    kind: ProjectKind,
    registered_before: bool,
    discard_fails: bool,
    discards: usize,
    error: Option<ErrorKind>,
    written: bool,
}

#[test]
fn register_project_with_drops_a_replaced_index_once() {
    let rows = [
        Row {
            name: "a first overlay layer",
            kind: ProjectKind::Overlay,
            registered_before: false,
            discard_fails: false,
            discards: 1,
            error: None,
            written: true,
        },
        Row {
            name: "the same overlay layer again",
            kind: ProjectKind::Overlay,
            registered_before: true,
            discard_fails: false,
            discards: 0,
            error: None,
            written: true,
        },
        Row {
            name: "a first index layer on an unseeded record",
            kind: ProjectKind::Index,
            registered_before: false,
            discard_fails: false,
            discards: 0,
            error: None,
            written: true,
        },
        Row {
            name: "a first overlay layer whose drop would block",
            kind: ProjectKind::Overlay,
            registered_before: false,
            discard_fails: true,
            discards: 1,
            error: Some(ErrorKind::WouldBlock),
            written: false,
        },
    ];
    for row in rows {
        let state = temp_dir("register-with-state");
        let tree = temp_dir("register-with-root");
        let root = tree.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let opts = RegisterOptions {
            base: Some(tree.join("base").to_string_lossy().into_owned()),
            kind: Some(row.kind),
            ..RegisterOptions::default()
        };
        if row.registered_before {
            register_project_with(&state, &root, &opts, &|_: &Path| Ok(())).unwrap();
        }
        let calls = Cell::new(0);
        let discard = |_: &Path| -> io::Result<()> {
            calls.set(calls.get() + 1);
            if row.discard_fails {
                return Err(io::Error::new(ErrorKind::WouldBlock, "in use"));
            }
            Ok(())
        };
        let result = register_project_with(&state, &root, &opts, &discard);
        let canonical = root_string(&root);
        assert_eq!(calls.get(), row.discards, "{}: discard calls", row.name);
        assert_eq!(result.as_ref().err().map(io::Error::kind), row.error, "{}: error", row.name);
        assert_eq!(layer_path(&state, &canonical).exists(), row.written, "{}: layer file", row.name);
        assert_eq!(record_path(&state, &canonical).exists(), row.written, "{}: record file", row.name);
    }
}
