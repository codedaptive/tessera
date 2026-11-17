//! `rust_path_loads`: each file a project `#[path]` loads, and the declarations that load it.

use std::collections::HashMap;
use std::sync::Arc;

use super::rust_path_decl::RustPathDecl;
use super::rust_path_decls_in::rust_path_decls_in;
use crate::rust::RustCx;

/// Each file a `#[path]` of the project loads → the declarations that load it, in the index's file order: every
/// indexed file's declarations, read once per memo (fork 4fdda779 name-matcher.ts:10175-10190). A declaration with no
/// known target (a `cfg_attr` one, one leaving the project) loads nothing.
pub(crate) fn rust_path_loads(cx: RustCx) -> Arc<HashMap<String, Vec<RustPathDecl>>> {
    if let Some(hit) = cx.memo.path_loads.get("") {
        return hit;
    }
    let mut out: HashMap<String, Vec<RustPathDecl>> = HashMap::new();
    for file in cx.ctx.get_all_files() {
        for decl in rust_path_decls_in(&file, cx).iter() {
            if let Some(target) = &decl.target {
                out.entry(target.clone()).or_default().push(decl.clone());
            }
        }
    }
    cx.memo.path_loads.put(String::new(), Arc::new(out))
}
