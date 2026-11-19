//! `module_config_snapshot`: the module-config files as the project holds them now.

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::config_file_digest::config_file_digest;
use super::parse_module_config_snapshot::parse_module_config_snapshot;
use super::recording_context::RecordingContext;
use crate::context::ResolutionContext;
use crate::path_aliases::load_project_aliases;

/// The root configs the alias loader looks for, keyed present or not so one that appears is seen (fork 4fdda779
/// src/resolution/index.ts:256, the tsconfig and jsconfig names this crate reads).
const ROOT_FILES: [&str; 3] = ["tsconfig.json", "jsconfig.json", "tsconfig.base.json"];

/// The snapshot to store with the index (fork 4fdda779 src/resolution/index.ts:3368-3379, :278-288), as compact JSON
/// sorted by key. Its keys are `ROOT_FILES`, every file `load_project_aliases(ctx, "")` reads (the `extends` chain,
/// inside the root or outside it), and every key of `previous`, so a config this call did not reach still counts; a
/// `go.mod` is keyed only that way, since `resolved_module_config_snapshot` alone adds the Go modules. Each key's
/// entry is `config_file_digest` of the file's path and text, or `absent` when `ctx` cannot read it.
pub fn module_config_snapshot(ctx: &dyn ResolutionContext, previous: Option<&str>) -> String {
    let recording = RecordingContext {
        inner: ctx,
        read: RefCell::new(BTreeSet::new()),
    };
    // Only the files the loader reads matter here, not the aliases it returns.
    load_project_aliases(&recording, "");
    let mut files = recording.read.into_inner();
    files.extend(ROOT_FILES.map(String::from));
    files.extend(parse_module_config_snapshot(previous).into_keys());
    let entries: serde_json::Map<String, serde_json::Value> = files
        .into_iter()
        .map(|rel| {
            let entry = ctx
                .read_file(&rel)
                .map_or_else(|| "absent".to_string(), |text| config_file_digest(&rel, &text));
            (rel, serde_json::Value::String(entry))
        })
        .collect();
    serde_json::Value::Object(entries).to_string()
}
