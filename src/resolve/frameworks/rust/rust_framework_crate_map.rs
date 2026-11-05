//! Manifest aliases for Rust framework module resolution, cached for the resolver's one context.

use super::expand_rust_members::expand_rust_members;
use crate::resolve::rust::{cargo::{parse_package_name, parse_workspace_members}, RustCx};
use std::sync::Arc;

fn add_alias(map: &mut Vec<(String, String)>, alias: String, member: &str) {
    // Map.set replaces a value without moving its original insertion position.
    if let Some((_, dir)) = map.iter_mut().find(|(name, _)| *name == alias) {
        *dir = member.to_string();
    } else {
        map.push((alias, member.to_string()));
    }
}

pub(super) fn rust_framework_crate_map(cx: RustCx) -> Arc<Vec<(String, String)>> {
    if let Some(map) = cx.memo.framework_crate_map.get("") {
        return map;
    }
    let mut map = Vec::new();
    if let Some(manifest) = cx.ctx.read_file("Cargo.toml") {
        for member in expand_rust_members(&parse_workspace_members(&manifest), cx.ctx) {
            let Some(name) = cx.ctx.read_file(&format!("{member}/Cargo.toml")).and_then(|text| parse_package_name(&text)).filter(|name| !name.is_empty()) else {
                continue;
            };
            add_alias(&mut map, name.clone(), &member);
            if name.contains('-') {
                add_alias(&mut map, name.replace('-', "_"), &member);
            }
        }
    }
    cx.memo.framework_crate_map.put(String::new(), Arc::new(map))
}
