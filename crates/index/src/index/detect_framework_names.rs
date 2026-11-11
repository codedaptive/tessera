//! Detect frameworks once per indexing run, retaining registry order.

use std::path::Path;

use super::DetectionContext;
use ::resolve::frameworks::FrameworkRegistry;

/// The fork's `ensureDetectedFrameworks` name handoff (`4fdda779`, `src/extraction/index.ts`:2302-2309).
pub(crate) fn detect_framework_names(root: &Path, files: &[String]) -> Vec<String> {
    FrameworkRegistry::default()
        .detect(&DetectionContext::new(root, files))
        .iter()
        .map(|resolver| resolver.name().to_string())
        .collect()
}
