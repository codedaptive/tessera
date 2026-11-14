//! `DartMemo`: Dart's exact-name scope evidence, kept in `ExactNameMemo`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::library::DartLibraries;
use super::local_scope::DartFileScopes;

/// The memos of Dart's library-visibility filters and ranking (fork `dart-libraries.ts` `Memo` at 4fdda779): each
/// file's directives, the pub packages, their `path:` dependencies, library names, each file's library, parts,
/// exports, scope and imports. The library model locks them for one question at a time. Beside them, each file's
/// parameter and local scopes (`local_scope`). `clear` drops them all.
#[derive(Debug, Default)]
pub(crate) struct DartMemo {
    pub(super) libraries: Mutex<DartLibraries>,
    /// Per file: the parameters and locals it binds, `None` for a file that cannot be read (fork
    /// `dart-local-scope.ts` `memos`, `:43`).
    pub(super) local_scopes: Mutex<HashMap<String, Option<Arc<DartFileScopes>>>>,
}
