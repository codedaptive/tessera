//! `dart_library_files`: the files of a Dart file's library, as its code names them.

use std::collections::HashSet;

use super::super::chain_text::dart_code_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;

/// The files of `file_path`'s library (fork `dartLibraryFiles`, `name-matcher.ts:5945-5954`): itself, its `part`s,
/// and the file it is `part of` with that file's parts, as `dart_code_of` reads them. Only a `part of` written with
/// a URI names its parent; one written with a library name (`part of example;`) leaves the file alone in its set, as
/// the fork's `dartCodeOf` reads only quoted URIs (`name-matcher.ts:5469-5471`).
pub(crate) fn dart_library_files(file_path: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> HashSet<String> {
    let mut files = HashSet::from([file_path.to_owned()]);
    let Some(code) = dart_code_of(file_path, ctx, memo) else {
        return files;
    };
    files.extend(code.parts.iter().cloned());
    if let Some(parent) = &code.part_of {
        files.insert(parent.clone());
        files.extend(dart_code_of(parent, ctx, memo).into_iter().flat_map(|parent| parent.parts.clone()));
    }
    files
}
