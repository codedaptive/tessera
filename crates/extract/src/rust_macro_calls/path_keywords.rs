//! `PATH_KEYWORDS`: the keywords a Rust path may start with or hold as a segment.

/// `self.m()`, `Self::f()`, `super::f()`, `crate::f()`: keywords that read as path segments, not as syntax.
pub(crate) const PATH_KEYWORDS: &[&str] = &["self", "Self", "super", "crate"];
