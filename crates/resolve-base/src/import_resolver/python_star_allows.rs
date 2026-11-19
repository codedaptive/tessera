//! `python_star_allows`: whether `from <file> import *` binds a name (fork `pythonStarAllows`,
//! import-resolver.ts:1209-1212 at 4fdda779).

use crate::context::ResolutionContext;
use crate::import_text::python_star_exports;

/// Whether `from <file> import *` binds `name`: one of the names the module's literal `__all__` lists, or, when its
/// `__all__` is absent, empty or not a literal list, or the file cannot be read, any name that does not start with `_`.
pub(super) fn python_star_allows(file: &str, name: &str, ctx: &dyn ResolutionContext) -> bool {
    match ctx
        .read_file(file)
        .and_then(|content| python_star_exports(&content))
    {
        Some(names) => names.contains(name),
        None => !name.starts_with('_'),
    }
}
