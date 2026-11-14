//! `DartMemo`: Dart's exact-name scope evidence, kept in `ExactNameMemo`.

use std::sync::Mutex;

use super::library::DartLibraries;

/// The memos of Dart's library-visibility filters and ranking (fork `dart-libraries.ts` `Memo` at 4fdda779): each
/// file's directives, the pub packages, their `path:` dependencies, library names, each file's library, parts,
/// exports, scope and imports. The library model locks them for one question at a time. `clear` drops them.
#[derive(Debug, Default)]
pub(crate) struct DartMemo {
    pub(super) libraries: Mutex<DartLibraries>,
}
