//! `resolved_module_config_snapshot`: the module-config files resolution has read, to stamp after it.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

use super::module_config_digest::module_config_digest;
use super::module_config_snapshot::module_config_snapshot;
use super::parse_module_config_snapshot::parse_module_config_snapshot;
use super::recording_context::RecordingContext;
use crate::context::ResolutionContext;
use crate::path_aliases::load_project_aliases;
use crate::paths::{dir_of, join_path};

/// The snapshot to stamp once resolution has run (fork 4fdda779 src/index.ts:1028-1033,
/// `stampModuleConfigSnapshotIfMoved`, called at :1875), as compact JSON sorted by key. Its keys are those of
/// `module_config_snapshot(ctx, previous)` plus every file the nearest-config walk reads for the indexed files' folders
/// (src/resolution/index.ts:1216-1239): a nested tsconfig or jsconfig and its `extends` chain. Each new key's entry is
/// `module_config_digest` of the file's `extends`, `baseUrl` and `paths`, or `absent` when `ctx` cannot read it.
/// `module_config_snapshot` is the pre-resolution check and leaves the nested configs out, so one that resolution has
/// not read yet does not count as changed; the fork adds them to the stored snapshot only after resolution, as this
/// does.
pub fn resolved_module_config_snapshot(ctx: &dyn ResolutionContext, previous: Option<&str>) -> String {
    let mut entries = parse_module_config_snapshot(Some(&module_config_snapshot(ctx, previous)));
    for rel in nested_tsconfig_reads(ctx) {
        if !entries.contains_key(&rel) {
            let entry = ctx
                .read_file(&rel)
                .map_or_else(|| "absent".to_string(), |text| module_config_digest(&text));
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
