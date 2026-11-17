//! The class or function a Python module declares, as seen from a file.

use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node, NodeKind};

use super::PythonDefKind;

/// The class `class_name` declared in the Python module `module_path` as seen from `from_file` (`pkg.a`, `.a`,
/// `..core`), or `None` (fork `pythonModuleClass`, name-matcher.ts:28347-28373). A relative path is anchored at
/// `from_file`'s directory, one level up per dot after the first, and `None` when it climbs past the root. The
/// module is `<rel>.py`, `<rel>/__init__.py` or `<rel>.pyi`; an absolute one also matches under a source root by
/// path suffix (`src/pkg/a.py`). The node must be unique among Python nodes of that name and kind; with
/// `PythonDefKind::Function` only a module-level function (qualified name equal to its name) counts. A class a
/// package `__init__` re-exports from another file is not found.
pub(crate) fn python_module_class(
    module_path: &str,
    class_name: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    kind: PythonDefKind,
) -> Option<Node> {
    let dots = module_path.len() - module_path.trim_start_matches('.').len();
    let mut rel = module_path[dots..].replace('.', "/");
    if dots > 0 {
        let from = from_file.replace('\\', "/");
        let mut dir: Vec<&str> = from.split('/').collect();
        dir.pop();
        for _ in 1..dots {
            dir.pop()?;
        }
        if !rel.is_empty() {
            dir.push(&rel);
        }
        rel = dir.join("/");
    }
    if rel.is_empty() {
        return None;
    }
    let wanted = [format!("{rel}.py"), format!("{rel}/__init__.py"), format!("{rel}.pyi")];
    let node_kind = match kind {
        PythonDefKind::Class => NodeKind::Class,
        PythonDefKind::Function => NodeKind::Function,
    };
    let mut hits = ctx.get_nodes_by_name(class_name).into_iter().filter(|n| {
        let fp = n.file_path.replace('\\', "/");
        n.kind == node_kind
            && n.language == Language::Python
            && (kind == PythonDefKind::Class || n.qualified_name == n.name)
            && wanted.iter().any(|w| fp == *w || (dots == 0 && fp.ends_with(&format!("/{w}"))))
    });
    let hit = hits.next()?;
    hits.next().is_none().then_some(hit)
}
