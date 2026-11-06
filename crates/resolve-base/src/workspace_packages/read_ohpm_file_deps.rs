//! `read_ohpm_file_deps`: the `file:` dependencies of an oh-package.json5.

use crate::resolve::context::ResolutionContext;
use crate::resolve::jsonc::{read_jsonc_file, OrderedJson};

/// The `file:` dependencies of one oh-package.json5 as (name, target as written). Registry dependencies
/// (`"@ohos/axios": "^2.0.0"`) are ignored and stay external.
pub(super) fn read_ohpm_file_deps(
    ctx: &dyn ResolutionContext,
    manifest: &str,
) -> Vec<(String, String)> {
    let Some(parsed) = read_jsonc_file(ctx, manifest) else {
        return Vec::new();
    };
    let deps = parsed
        .get("dependencies")
        .and_then(OrderedJson::entries)
        .unwrap_or_default();
    deps.iter()
        .filter_map(|(name, value)| {
            let target = value.as_str()?.strip_prefix("file:")?.trim();
            (!target.is_empty()).then(|| (name.clone(), target.to_string()))
        })
        .collect()
}
