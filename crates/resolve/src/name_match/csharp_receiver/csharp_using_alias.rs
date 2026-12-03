//! `csharp_using_alias`: the type a C# file's `using Name = …;` aliases a name to.

use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// Fork's alias pattern (name-matcher.ts:6943), with JavaScript's ASCII `\w` written out: `using A = B.C;`,
/// `global using A = global::B.C<T>;`, one per line.
const ALIAS: &str = r"(?m)^\s*(?:global\s+)?using\s+([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(?:global::)?([A-Za-z0-9_.]+)\s*(?:<[^;>]*>)?\s*;";

/// Fork `csharpUsingAlias` (name-matcher.ts:6932-6949): the simple name (last dotted segment) of the type that the
/// calling file's `using name = Some.Namespace.Type;` (or `global using`) aliases `name` to; the last such line
/// wins. `None` for a name that is not one identifier, an unreadable file or no alias. The fork's per-context memo of
/// each file's aliases is not kept: the file is read on each call.
pub(crate) fn csharp_using_alias(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
    let identifier = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !identifier {
        return None;
    }
    let source = ctx.read_file(&r.file_path)?;
    cached_regex(ALIAS)?
        .captures_iter(&source)
        .filter(|c| &c[1] == name)
        .last()
        .and_then(|c| c[2].rsplit('.').next().map(str::to_owned))
}
