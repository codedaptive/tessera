//! How the code around a Python reference binds the receiver it reads.

use crate::context::ResolutionContext;
use crate::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};

use super::{python_scope_binding, python_statement_binds_at, PythonReceiverBinding};
use crate::python::text::PYTHON_IDENTIFIER;

/// How the code around the Python reference `r` binds `name`, the receiver of a dotted reference (fork
/// `pythonReceiverBinding`, name-matcher.ts:766-777). `Module` for another language or a name that is no
/// identifier. A lambda or comprehension on `r`'s own statement binding it (`python_statement_binds_at`) gives
/// `Local`. Otherwise the functions and methods around `r`'s line decide, innermost first, as a closure reads the
/// binding of the function nearest it: the first that binds `name` (`python_scope_binding`) answers, and with none
/// it is `Module`. Not ported: the fork's per-context memo of each scan (`pythonNameScan`); each call reads again.
pub fn python_receiver_binding(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> PythonReceiverBinding {
    let identifier = PYTHON_IDENTIFIER.as_ref().is_some_and(|re| re.is_match(name));
    if r.language != Language::Python || !identifier {
        return PythonReceiverBinding::Module;
    }
    if python_statement_binds_at(name, r, ctx) {
        return PythonReceiverBinding::Local;
    }
    let index = function_index(&r.file_path, ctx);
    let mut at = index.innermost.get(r.line as usize).copied().flatten();
    while let Some(i) = at {
        if let Some(binding) = python_scope_binding(&index.functions[i], name, ctx) {
            return binding;
        }
        at = index.parent[i];
    }
    PythonReceiverBinding::Module
}

/// A file's functions and methods with the innermost one around each line and the one around each function.
struct FunctionIndex {
    /// Outer before inner: by start line, the longer first.
    functions: Vec<Node>,
    /// Per 1-based line, the index of the innermost function around it.
    innermost: Vec<Option<usize>>,
    /// Per function, the index of the function around its own start line.
    parent: Vec<Option<usize>>,
}

/// The `FunctionIndex` of `file_path` (fork `pythonFunctionIndex`, name-matcher.ts:783-797).
fn function_index(file_path: &str, ctx: &dyn ResolutionContext) -> FunctionIndex {
    let mut functions: Vec<Node> = ctx
        .get_nodes_in_file(file_path)
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method))
        .collect();
    functions.sort_by(|a, b| a.start_line.cmp(&b.start_line).then(b.end_line.cmp(&a.end_line)));
    let size = functions.iter().map(|f| f.end_line as usize).max().unwrap_or(0) + 2;
    let mut innermost: Vec<Option<usize>> = vec![None; size];
    let mut parent = vec![None; functions.len()];
    for (i, f) in functions.iter().enumerate() {
        let (start, end) = (f.start_line as usize, f.end_line as usize);
        parent[i] = innermost[start];
        if start <= end {
            innermost[start..=end].fill(Some(i));
        }
    }
    FunctionIndex { functions, innermost, parent }
}
