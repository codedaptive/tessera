//! Local Rust module paths precede the manifest's library and binary crate roots.

use super::rust_framework_crate_map::rust_framework_crate_map;
use crate::resolve::rust::RustCx;
use crate::shared::NodeKind;

pub(super) fn resolve_rust_module(name: &str, cx: RustCx) -> Option<(String, bool)> {
    let mut paths = vec![(format!("src/{name}.rs"), false), (format!("src/{name}/mod.rs"), false)];
    if let Some((_, dir)) = rust_framework_crate_map(cx).iter().find(|(alias, _)| alias == name) {
        paths.extend([(format!("{dir}/src/lib.rs"), true), (format!("{dir}/src/main.rs"), true)]);
    }
    for (path, workspace) in paths {
        if !cx.ctx.file_exists(&path) {
            continue;
        }
        let nodes = cx.ctx.get_nodes_in_file(&path);
        if let Some(node) = nodes.iter().find(|n| n.kind == NodeKind::Module).or_else(|| nodes.first()) {
            return Some((node.id.clone(), workspace));
        }
    }
    None
}
