//! The module a Python function binds a name to with a local `import a.b as name`.

use std::collections::BTreeSet;

use crate::context::ResolutionContext;
use crate::types::UnresolvedRef;
use ::shared::{Language, NodeKind};

use crate::python::module_scope::{
    python_binds_locally, python_line_bindings, python_member_lines, python_own_lines, python_statement_starts,
    PythonBinding,
};

/// The module `name` is bound to by an `import a.b as name` written in the function around `r` (fork
/// `pythonFunctionModuleAlias`, name-matcher.ts:715-738). The file's import mappings read only module-level `import`
/// lines, so such a function-local alias has none. The functions and methods around `r`'s line are read innermost
/// first; the first whose own lines bind `name` at all decides: `Some` only when every binding there is an import of
/// one dotted module (`a.b:*`) and the name is no parameter or other local (`python_binds_locally`, imports not
/// counting); `None` when it binds the name any other way, to several modules, or to an undotted module (an optional
/// dependency's name can match any project file's basename).
pub fn python_function_module_alias(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    // Fork `^\w+$`, `\w` ASCII.
    let word = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if r.language != Language::Python || !word {
        return None;
    }
    let lines = python_member_lines(&r.file_path, ctx);
    let statements = python_statement_starts(&r.file_path, ctx);
    let mut scopes: Vec<_> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| {
            matches!(n.kind, NodeKind::Function | NodeKind::Method) && n.start_line <= r.line && n.end_line >= r.line
        })
        .collect();
    scopes.sort_by(|a, b| b.start_line.cmp(&a.start_line));
    for scope in &scopes {
        let bindings: Vec<PythonBinding> = python_own_lines(Some(scope), &r.file_path, ctx)
            .into_iter()
            .flat_map(|i| python_line_bindings(&lines, i, &statements, name))
            .collect();
        if bindings.is_empty() {
            continue;
        }
        let modules: BTreeSet<&str> = bindings
            .iter()
            .map(|b| match b {
                PythonBinding::Import { key } => key.strip_suffix(":*").unwrap_or(""),
                _ => "",
            })
            .collect();
        let only = (modules.len() == 1).then(|| modules.first().copied()).flatten();
        return only
            .filter(|m| m.contains('.') && !python_binds_locally(name, r, ctx, false))
            .map(String::from);
    }
    None
}
