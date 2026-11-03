//! Minimal real-store rows shared by context channel tests.
use crate::shared::{Language, NodeKind};
use crate::tools::project::test_project::{node, TestProject};
pub(super) fn context_retrieval_fixture(label: &str) -> TestProject {
    TestProject::with_rows(
        label,
        &[
            node(
                "AlphaService",
                NodeKind::Class,
                "src/alpha.rs",
                Language::Rust,
            ),
            node(
                "getProfileInfoV2",
                NodeKind::Method,
                "src/profile.rs",
                Language::Rust,
            ),
            node(
                "profileHelper",
                NodeKind::Function,
                "src/profile.rs",
                Language::Rust,
            ),
        ],
        &[],
        &[],
        false,
    )
}
