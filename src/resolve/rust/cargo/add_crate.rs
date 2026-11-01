//! `add_crate`: add the crate a directory's manifest declares to the graph being read.

use super::graph_build::GraphBuild;
use super::parse_package_name::parse_package_name;
use super::parse_target_paths::parse_target_paths;
use super::rust_crate::RustCrate;
use crate::resolve::paths::normalize_path;
use crate::resolve::rust::RustCx;

/// Adds the crate whose manifest is `dir/Cargo.toml` (`Cargo.toml` for `""`), queued for its dependencies to be read
/// (the fork's `add`). The name is read from the `[package]` section (axum-core's manifest writes `categories = [ … ]`
/// above its `name`), `-` as `_`. True when the graph holds the crate, already or now; false for no manifest or no
/// package name.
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
    let file = |rel: &str| normalize_path(&if dir.is_empty() { rel.to_string() } else { format!("{dir}/{rel}") });
    let krate = RustCrate {
        name: name.clone(),
        lib: targets.lib.as_deref().map(file),
        bins: targets.bins.iter().map(|b| file(b)).collect(),
        ..RustCrate::default()
    };
    build.graph.crates.insert(dir.to_string(), krate);
    build.manifests.insert(dir.to_string(), text);
    build.by_name.entry(name).or_insert_with(|| dir.to_string());
    build.queue.push(dir.to_string());
    true
}
