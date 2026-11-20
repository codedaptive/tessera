//! `add_crate`: add the crate a directory's manifest declares to the graph being read.

use super::graph_build::GraphBuild;
use ::resolve_base::cargo_manifest::parse_package_name;
use ::resolve_base::cargo_manifest::parse_target_paths;
use super::rust_crate::RustCrate;
use ::resolve_base::paths::{escapes_root, normalize_path};
use crate::rust::RustCx;

/// Adds the crate whose manifest is `dir/Cargo.toml` (`Cargo.toml` for `""`), queued for its dependencies to be read
/// (fork 4fdda779 `add`). The name is read from the `[package]` section (axum-core's manifest writes `categories = [ … ]`
/// above its `name`), `-` as `_`. Explicit target paths are normalized and excluded when they leave the project.
/// True when the graph holds the crate, already or now; false for no manifest or no package name.
pub(super) fn add_crate(cx: RustCx, dir: &str, build: &mut GraphBuild) -> bool {
    if build.graph.crates.contains_key(dir) {
        return true;
    }
    let manifest = if dir.is_empty() { "Cargo.toml".to_string() } else { format!("{dir}/Cargo.toml") };
    let Some(text) = cx.ctx.read_file(&manifest) else {
        return false;
    };
    let Some(name) = parse_package_name(&text).map(|n| n.replace('-', "_")) else {
        return false;
    };
    let targets = parse_target_paths(&text);
    let join = |rel: &str| {
        let joined = if dir.is_empty() { rel.to_string() } else { format!("{dir}/{rel}") };
        // normalize_path drops a leading `/`; test absoluteness first (fork 4fdda779).
        if joined.starts_with('/') {
            return None;
        }
        let normalized = normalize_path(&joined);
        (!escapes_root(&normalized)).then_some(normalized)
    };
    let krate = RustCrate {
        name: name.clone(),
        lib: targets.lib.as_deref().and_then(join),
        bins: targets.bins.iter().filter_map(|b| join(b)).collect(),
        others: targets.others.iter().filter_map(|o| join(o)).collect(),
        ..RustCrate::default()
    };
    build.graph.crates.insert(dir.to_string(), krate);
    build.manifests.insert(dir.to_string(), text);
    build.by_name.entry(name).or_insert_with(|| dir.to_string());
    build.queue.push(dir.to_string());
    true
}
