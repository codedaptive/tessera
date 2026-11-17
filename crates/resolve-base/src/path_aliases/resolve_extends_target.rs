//! `resolve_extends_target`: find the config an `extends` value names.

use crate::context::ResolutionContext;
use crate::paths::dir_of;
use crate::paths::escapes_root;
use crate::paths::join_path;

/// The first of `base`, `base.json` and `base/tsconfig.json` that can be read. The fork's `resolveExtendsTarget`
/// (path-aliases.ts:150-165) probes with `fs.statSync` and no containment, so an `extends` outside the root is
/// followed; `read_file` is not held to the root, where `file_exists` is. A config that is not UTF-8 counts as
/// missing here, so the next candidate is taken; the fork's `statSync` selects it, and its lossy `utf-8` read
/// (path-aliases.ts:237) may still parse it.
fn first_file(ctx: &dyn ResolutionContext, base: &str) -> Option<String> {
    let json = format!("{base}.json");
    let index = join_path(base, "tsconfig.json");
    [base.to_string(), json, index]
        .into_iter()
        .find(|c| ctx.read_file(c).is_some())
}

/// Locates an `extends` target the way tsc does: `./x`-style values are relative to the referencing config, anything
/// else is a node_modules package specifier found by walking up from that config. A missing `.json` is implied and a
/// bare package name means its `tsconfig.json`.
pub(super) fn resolve_extends_target(
    ctx: &dyn ResolutionContext,
    spec: &str,
    from_dir: &str,
) -> Option<String> {
    if spec.starts_with('/') {
        return None;
    }
    if spec.starts_with("./") || spec.starts_with("../") {
        return first_file(ctx, &join_path(from_dir, spec));
    }
    let mut dir = from_dir.to_string();
    loop {
        if let Some(found) = first_file(ctx, &join_path(&dir, &format!("node_modules/{spec}"))) {
            return Some(found);
        }
        if dir.is_empty() || escapes_root(&dir) {
            return None;
        }
        dir = dir_of(&dir).to_string();
    }
}
