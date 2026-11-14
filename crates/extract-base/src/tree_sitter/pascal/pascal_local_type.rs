//! The declared type of a name the enclosing Pascal routines declare (the fork's pascalLocalType,
//! tree-sitter.ts:9921-9932).

use super::super::ExtractorContext;

impl ExtractorContext<'_> {
    /// `Some(type)` for a name (lowercased) the walked scopes declare, innermost first, or else the text header at
    /// index `text` of `text_routines` declares (`Some(None)`: declared with no type a name stands for); `None` when
    /// none declares it.
    pub(crate) fn pascal_local_type(&self, lower: &str, text: Option<usize>) -> Option<Option<String>> {
        if let Some(scope) = self.pascal.scopes.iter().rev().find(|scope| scope.locals.contains_key(lower)) {
            return scope.locals.get(lower).cloned();
        }
        let routines = self.pascal.text_routines.as_deref()?;
        routines.get(text?)?.locals.get(lower).cloned()
    }
}
