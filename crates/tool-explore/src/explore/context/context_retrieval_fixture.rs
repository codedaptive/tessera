//! Minimal real-store rows shared by context channel tests.
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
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
