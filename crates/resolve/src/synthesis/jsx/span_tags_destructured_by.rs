//! `SpanTags::destructured_by` (4fdda779 callback-synthesizer.ts:2345-2351).

use super::destructures::destructures;
use super::line_end::line_end;
use super::span_tags::SpanTags;

impl SpanTags {
    /// Whether the span's code destructures `name` through its `index`th line (`destructures`), read once per line
    /// and name.
    pub(super) fn destructured_by(&self, name: &str, index: usize) -> bool {
        let key = (index, name.to_string());
        if let Some(&binds) = self.destructured.borrow().get(&key) {
            return binds;
        }
        let binds = destructures(&self.src, name, line_end(&self.src, index));
        self.destructured.borrow_mut().insert(key, binds);
        binds
    }
}
