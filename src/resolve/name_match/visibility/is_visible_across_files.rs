//! `is_visible_across_files`: can a reference's file name a declaration at all?

use super::is_minified_script::is_minified_script;
use super::is_test_suite_path::is_test_suite_path;
use super::private_is_file_local::private_is_file_local;
use crate::resolve::context::ResolutionContext;
use crate::resolve::objc::is_objc_file_local_elsewhere;
use crate::resolve::types::UnresolvedRef;
use crate::shared::{is_test_path, Node, Visibility};

/// Whether `candidate` can be named from `r`'s file, by what its language says of its visibility (fork
/// `isVisibleAcrossFiles`). The driver asks it of the target the name match settled on, so a rejection leaves the
/// reference unresolved (it is never a filter on the candidates, which would promote a runner-up); `match_fuzzy` asks
/// it of its one survivor.
///
/// - A declaration in the reference's own file is always visible.
/// - A minified or bundled script's names are mangled (`is_minified_script`): healthchecks' `$(…)` calls (jQuery, a
///   global) went to a one-letter helper inside bootstrap-native.min.js.
/// - A test suite (`is_test_suite_path`) is not linked into the program: only test code names its symbols.
/// - An Objective-C source file's own C types and globals stay its own (`is_objc_file_local_elsewhere`).
/// - In a language whose `private` is file-local (`private_is_file_local`), a `private` declaration stays in its file.
///
/// The fork's clauses for Go, Rust, Dart, C and C++, Lua, R, PHP and Java type names, C# and Scala scopes, Kotlin's
/// private types, Svelte and Vue component scripts, and ES modules (`isCrossFileReachable`) come with their languages'
/// features; a test suite a C or C++ file includes (`isIncludedCppTestSuite`) comes with C and C++. Markdown, the rest
/// of `isCrossFileReachable`, is no language here.
pub(crate) fn is_visible_across_files(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    if candidate.file_path == r.file_path {
        return true;
    }
    if is_minified_script(&candidate.file_path, ctx) {
        return false;
    }
    if is_test_suite_path(&candidate.file_path) && !is_test_path(&r.file_path) {
        return false;
    }
    if is_objc_file_local_elsewhere(candidate, r) {
        return false;
    }
    !(private_is_file_local(candidate.language)
        && candidate.visibility == Some(Visibility::Private))
}
