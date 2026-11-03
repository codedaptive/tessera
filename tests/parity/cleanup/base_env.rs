//! The environment a harness run is given: its folders under the sandbox, the fixture corpus cache and the fake
//! adapter's log folder (the sandbox itself). PATH and the system temp directory are retained for local tools.
use std::path::Path;

use super::FORK_COMMIT;

pub fn base_env(root: &Path, corpus_commit: &str) -> Vec<(String, String)> {
    let at = |rel: &str| root.join(rel).display().to_string();
    vec![
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
        ("HOME".to_string(), at("home")),
        ("LC_ALL".to_string(), "C".to_string()),
        ("PARITY_WORK".to_string(), at("work")),
        ("CORPUS_SOURCE".to_string(), at("fixture/corpus")),
        ("CORPUS_COMMIT".to_string(), corpus_commit.to_string()),
        ("FORK_COMMIT".to_string(), FORK_COMMIT.to_string()),
        ("LANG_TEST_DIR".to_string(), at("lang_test")),
        ("FAKE_DIR".to_string(), root.display().to_string()),
    ]
}
