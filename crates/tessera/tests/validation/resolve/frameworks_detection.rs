//! The default framework detectors on mootx01-ce at commit `4e076e80da2779acfb84086b17f6173b0df5568e`.
//! The ignored test is a parity harness step (S-79); it reads `$PARITY_WORK/corpus`, or
//! `~/.cache/tessera-parity/corpus` when `PARITY_WORK` is unset. The pin is read, never checked out: the file list
//! comes from `git ls-tree` and file text from one long-lived `git cat-file --batch` process, both read-only. The
//! sample's working tree is not read. A missing sample fails the test.
//! Run: `make zone-test-one DIR=crates/tessera/tests/validation CARGO_TEST_ARGS='frameworks_detection -- --include-ignored'`.
//!
//! What this proves: the fifteen default detectors, run on the pin, name `swiftui` and `uikit` in registry order, and the
//! two files that make that so say what the lane cites. It does not prove the TypeScript runtime's answer: the fork
//! did not run here, and no runtime comparison is claimed.

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use ::resolve_base::context::ResolutionContext;
use ::resolve::frameworks::FrameworkRegistry;
use ::shared::Node;


const PIN: &str = "4e076e80da2779acfb84086b17f6173b0df5568e";

struct Batch {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
}

/// The pin as a resolution context: its files and their text. The graph reads answer no nodes, so the cics
/// detector, which asks `has_cobol_module` (the default reads each file's nodes), answers false from the empty graph,
/// not from the pin's files.
struct PinContext {
    files: Vec<String>,
    batch: RefCell<Batch>,
}

impl PinContext {
    fn open() -> PinContext {
        let repo = std::env::var_os("PARITY_WORK")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
                std::path::PathBuf::from(home.expect("HOME or USERPROFILE")).join(".cache/tessera-parity")
            })
            .join("corpus");
        let listing = Command::new("git")
            .arg("-C").arg(&repo).args(["ls-tree", "-r", "-z", "--name-only", PIN])
            .output()
            .expect("run git ls-tree on the parity pin");
        assert!(
            listing.status.success(),
            "git ls-tree of the pin failed: {}",
            String::from_utf8_lossy(&listing.stderr)
        );
        let mut files: Vec<String> = listing
            .stdout
            .split(|b| *b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect();
        files.sort();
        let mut child = Command::new("git")
            .arg("-C").arg(&repo).args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start git cat-file on the parity pin");
        let stdin = child.stdin.take().expect("cat-file stdin");
        let out = BufReader::new(child.stdout.take().expect("cat-file stdout"));
        PinContext {
            files,
            batch: RefCell::new(Batch { child, stdin, out }),
        }
    }

    /// One file's text at the pin, read through the batch process.
    fn blob(&self, path: &str) -> Option<String> {
        let mut batch = self.batch.borrow_mut();
        writeln!(batch.stdin, "{PIN}:{path}").ok()?;
        batch.stdin.flush().ok()?;
        let mut header = String::new();
        batch.out.read_line(&mut header).ok()?;
        let parts: Vec<&str> = header.split_whitespace().collect();
        if parts.len() != 3 || parts[1] != "blob" {
            return None;
        }
        let size: usize = parts[2].parse().ok()?;
        let mut content = vec![0u8; size + 1];
        batch.out.read_exact(&mut content).ok()?;
        content.truncate(size);
        String::from_utf8(content).ok()
    }
}

impl Drop for PinContext {
    fn drop(&mut self) {
        let batch = self.batch.get_mut();
        let _ = batch.child.kill();
        let _ = batch.child.wait();
    }
}

impl ResolutionContext for PinContext {
    fn get_nodes_in_file(&self, _file_path: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_name(&self, _name: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_qualified_name(&self, _qualified_name: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_node_by_id(&self, _id: &str) -> Option<Node> {
        None
    }
    fn get_all_files(&self) -> Vec<String> {
        self.files.clone()
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.files.binary_search_by(|f| f.as_str().cmp(path)).is_ok()
    }
    fn read_file(&self, path: &str) -> Option<String> {
        if self.is_indexed_file(path) {
            self.blob(path)
        } else {
            None
        }
    }
    fn file_exists(&self, path: &str) -> bool {
        self.is_indexed_file(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        let prefix = format!("{path}/");
        self.files.iter().any(|f| f.starts_with(&prefix))
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        let prefix = if path.is_empty() { String::new() } else { format!("{path}/") };
        let mut dirs: Vec<String> = self
            .files
            .iter()
            .filter_map(|f| f.strip_prefix(&prefix)?.split_once('/').map(|(dir, _)| dir.to_string()))
            .collect();
        dirs.sort();
        dirs.dedup();
        dirs
    }
    fn get_supertype_nodes(&self, _node_id: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_unresolved_supertype_names(&self, _node_id: &str) -> Vec<String> {
        Vec::new()
    }
}

/// Line `line` (1-based) of a file at the pin.
fn line_of(ctx: &PinContext, path: &str, line: usize) -> String {
    let text = ctx
        .blob(path)
        .unwrap_or_else(|| panic!("{path} is not a file at the pin"));
    text.lines()
        .nth(line - 1)
        .unwrap_or_else(|| panic!("{path} has fewer than {line} lines"))
        .to_string()
}

fn default_detected(ctx: &PinContext) -> Vec<String> {
    FrameworkRegistry::default()
        .detect(ctx)
        .iter()
        .map(|f| f.name().to_string())
        .collect()
}

#[test]
#[ignore = "a harness step: crates/tessera/tests/parity/bin/prepare-corpus.sh makes PARITY_WORK/corpus at the pin"]
fn the_default_detectors_on_the_pin_name_swiftui_then_uikit() {
    let ctx = PinContext::open();
    assert_eq!(default_detected(&ctx), ["swiftui", "uikit"]);
}

#[test]
#[ignore = "a harness step: crates/tessera/tests/parity/bin/prepare-corpus.sh makes PARITY_WORK/corpus at the pin"]
fn the_swiftui_witness_at_the_pin_is_the_setup_app_import_on_line_seven() {
    let ctx = PinContext::open();
    let line = line_of(&ctx, "apps/Mootx01-Setup/Sources/Mootx01Setup/Mootx01SetupApp.swift", 7);
    assert_eq!(line.trim(), "import SwiftUI");
}

#[test]
#[ignore = "a harness step: crates/tessera/tests/parity/bin/prepare-corpus.sh makes PARITY_WORK/corpus at the pin"]
fn the_uikit_witness_at_the_pin_is_the_share_controller_import_on_line_five() {
    let ctx = PinContext::open();
    let line = line_of(&ctx, "apps/Mootx01-App/ShareExtension/ShareViewController.swift", 5);
    assert_eq!(line.trim(), "import UIKit");
}

#[test]
#[ignore = "a harness step: crates/tessera/tests/parity/bin/prepare-corpus.sh makes PARITY_WORK/corpus at the pin"]
fn the_rust_detector_is_false_at_the_pin_which_has_no_root_manifest() {
    let ctx = PinContext::open();
    let rust = FrameworkRegistry::default().get("rust").expect("the rust resolver");
    assert_eq!(rust.detect(&ctx), Ok(false));
}

#[test]
#[ignore = "a harness step: crates/tessera/tests/parity/bin/prepare-corpus.sh makes PARITY_WORK/corpus at the pin"]
fn the_vapor_detector_is_false_at_the_pin() {
    let ctx = PinContext::open();
    let vapor = FrameworkRegistry::default().get("vapor").expect("the vapor resolver");
    assert_eq!(vapor.detect(&ctx), Ok(false));
}

#[test]
#[ignore = "a harness step: crates/tessera/tests/parity/bin/prepare-corpus.sh makes PARITY_WORK/corpus at the pin"]
fn the_swift_objc_bridge_detector_is_false_at_the_pin_which_has_no_objc_implementation() {
    let ctx = PinContext::open();
    let bridge = FrameworkRegistry::default()
        .get("swift-objc-bridge")
        .expect("the bridge resolver");
    assert_eq!(bridge.detect(&ctx), Ok(false));
}
