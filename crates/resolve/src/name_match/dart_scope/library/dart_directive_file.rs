//! `dart_directive_file`: the one project file a Dart directive's URI names.

use super::library_cx::LibraryCx;
use super::resolve_dart_uri::resolve_dart_uri;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;

/// The project file a Dart `import`, `export` or `part` written in `from` names by `uri` (fork `dartDirectiveFile`,
/// `dart-libraries.ts:550-553`): the file `resolve_dart_uri` gives when it gives exactly one. None for a `dart:`
/// library, a package outside the project, a path out of it, or a package name the project repeats with nothing to
/// say which.
pub(crate) fn dart_directive_file(
    from: &str,
    uri: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<String> {
    let mut files = LibraryCx::with(ctx, memo, |cx| resolve_dart_uri(from, uri, cx));
    if files.len() == 1 { files.pop() } else { None }
}
