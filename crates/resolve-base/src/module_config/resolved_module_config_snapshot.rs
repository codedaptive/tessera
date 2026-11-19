//! `resolved_module_config_snapshot`: the module-config files resolution has read, to stamp after it.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

use super::config_file_digest::config_file_digest;
use super::go_mod_module_path::go_mod_module_path;
use super::module_config_snapshot::module_config_snapshot;
use super::parse_module_config_snapshot::parse_module_config_snapshot;
use super::recording_context::RecordingContext;
use crate::context::ResolutionContext;
use crate::path_aliases::load_project_aliases;
use crate::paths::{dir_of, join_path};

/// The snapshot to stamp once resolution has run (fork 4fdda779 src/index.ts:1028-1033,
/// `stampModuleConfigSnapshotIfMoved`, called at :1875), as compact JSON sorted by key. Its keys are those of
/// `module_config_snapshot(ctx, previous)` plus every file the nearest-config walk reads for the indexed files' folders
/// (src/resolution/index.ts:1216-1239), a nested tsconfig or jsconfig and its `extends` chain, plus the root `go.mod`
/// (src/resolution/index.ts:256) and each `go.mod` the Go module walk finds (`go_mod_keys`). Each new key's entry is
/// `config_file_digest` of the file's path and text, or `absent` when `ctx` cannot read it.
/// `module_config_snapshot` is the pre-resolution check and leaves the nested configs and the `go.mod` files out, so
/// one that resolution has not read yet does not count as changed; the fork adds them to the stored snapshot only after
/// resolution, as this does.
pub fn resolved_module_config_snapshot(ctx: &dyn ResolutionContext, previous: Option<&str>) -> String {
    let mut entries = parse_module_config_snapshot(Some(&module_config_snapshot(ctx, previous)));
    for rel in nested_tsconfig_reads(ctx).into_iter().chain(go_mod_keys(ctx)) {
        if !entries.contains_key(&rel) {
            let entry = ctx
                .read_file(&rel)
                .map_or_else(|| "absent".to_string(), |text| config_file_digest(&rel, &text));
            entries.insert(rel, entry);
        }
    }
    // A map of strings to strings always serializes; the default is never reached.
    serde_json::to_string(&entries).unwrap_or_default()
}

/// Every file `load_nearest_aliases` reads for any indexed file: from each file's folder up to, not including, the
/// root, loading the aliases at each folder holding a `tsconfig.json` or `jsconfig.json` and stopping at the first that
/// has some. A folder already walked stops the walk, its reads being recorded already (the fork's per-folder cache,
/// src/resolution/index.ts:1221, :1237).
fn nested_tsconfig_reads(ctx: &dyn ResolutionContext) -> BTreeSet<String> {
    let recording = RecordingContext {
        inner: ctx,
        read: RefCell::new(BTreeSet::new()),
    };
    let files = ctx.get_all_files();
    let mut visited = HashSet::new();
    for file in &files {
        let mut dir = dir_of(file);
        while !dir.is_empty() && visited.insert(dir) {
            if ["tsconfig.json", "jsconfig.json"]
                .iter()
                .any(|name| ctx.file_exists(&join_path(dir, name)))
                && load_project_aliases(&recording, dir).is_some()
            {
                break;
            }
            dir = dir_of(dir);
        }
    }
    recording.read.into_inner()
}

/// The root `go.mod`, present or not, and every `go.mod` the fork's Go module walk keys (src/resolution/index.ts:791-805,
/// `nearestGoModule`, over the folders of :814-828, `getGoModules`): from the root and from the folder of each indexed
/// `.go` file, up toward the root, the first `go.mod` with a `module` directive, which stops the walk; the root stops
/// it too, as does a folder already walked (the fork's per-folder memo). A module under `testdata/` or a `_`- or
/// `.`-prefixed folder is keyed as well: the fork filters those only after keying them.
fn go_mod_keys(ctx: &dyn ResolutionContext) -> BTreeSet<String> {
    let files = ctx.get_all_files();
    let starts = std::iter::once("").chain(files.iter().filter(|f| f.ends_with(".go")).map(|f| dir_of(f)));
    let mut keys = BTreeSet::from(["go.mod".to_string()]);
    let mut visited = HashSet::new();
    for start in starts {
        let mut dir = start;
        while visited.insert(dir) {
            let go_mod = join_path(dir, "go.mod");
            if ctx.read_file(&go_mod).and_then(|text| go_mod_module_path(&text)).is_some() {
                keys.insert(go_mod);
                break;
            }
            if dir.is_empty() {
                break;
            }
            dir = dir_of(dir);
        }
    }
    keys
}
