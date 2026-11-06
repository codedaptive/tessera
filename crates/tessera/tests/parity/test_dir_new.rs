//! `TestDir::new`.
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::test_dir::TestDir;

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl TestDir {
    /// A new empty folder named after `label`, the process id and a counter, so tests running side by side, or two
    /// test runs at once, never share one.
    pub fn new(label: &str) -> TestDir {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("tessera-parity-{label}-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        TestDir { path }
    }
}
