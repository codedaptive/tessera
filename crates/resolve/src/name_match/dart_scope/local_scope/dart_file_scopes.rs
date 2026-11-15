//! `DartFileScopes`: the parameters and locals one Dart file binds.

use std::collections::HashMap;

use super::scope::Scope;

/// One Dart file's bindings (fork `DartFileScopes`, `dart-local-scope.ts:37-41`): the byte offset each line starts
/// at, and for each name the scopes it is bound in.
#[derive(Debug, Default)]
pub(crate) struct DartFileScopes {
    pub(super) line_starts: Vec<usize>,
    pub(super) names: HashMap<String, Vec<Scope>>,
}
