//! `Scopes::bind`: a name bound in one scope (4fdda779 frameworks/react.ts:1893, `scope.set`).

use super::loaded::Loaded;
use super::scope_id::ScopeId;
use super::scopes::Scopes;

impl Scopes {
    /// Bind `name` in `scope` to `value`, replacing what it held there.
    pub(super) fn bind(&mut self, scope: ScopeId, name: &str, value: Option<Loaded>) {
        self.0[scope].insert(name.to_string(), value);
    }
}
