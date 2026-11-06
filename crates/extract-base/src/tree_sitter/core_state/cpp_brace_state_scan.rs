//! Scanning a C++ source's braces once per file.

use super::CppBraceState;
use crate::cppmacro::scan_cpp_brace_scopes;
use crate::cppmacro::NestedIntervals;

impl CppBraceState {
    /// `None` when the source's braces don't balance; then the tree's own scopes stand.
    pub(crate) fn scan(source: &str) -> Option<Self> {
        let units: Vec<u16> = source.encode_utf16().collect();
        let scopes = scan_cpp_brace_scopes(&units)?;
        let mut utf16_at = Vec::with_capacity(source.len() + 1);
        let mut offset = 0;
        for c in source.chars() {
            utf16_at.extend(std::iter::repeat_n(offset, c.len_utf8()));
            offset += c.len_utf16();
        }
        utf16_at.push(offset);
        Some(Self {
            scopes,
            class_scopes: NestedIntervals::new(),
            class_scope_ids: Default::default(),
            utf16_at,
        })
    }
}
