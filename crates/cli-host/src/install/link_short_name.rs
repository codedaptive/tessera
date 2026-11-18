//! `link_short_name`: the `ts` symlink to the binary install uses.

use super::{
    find_short_name_owner::find_short_name_owner, install_env::InstallEnv, install_manifest::InstallManifest,
    item_kind::ItemKind, place_link::place_link, recorded_item::recorded_item,
};
use std::io::Write;
use std::path::Path;

/// The short name (spec items 4 and 5, R-27).
const SHORT_NAME: &str = "ts";

/// Links `~/.local/bin/ts` to `ours`, unless another program already answers to `ts` on PATH (moreutils ships one;
/// PATH's empty and relative entries are looked up from `env.cwd`) and `force` (`--short-name`) is off. With PATH
/// unset there is no entry to search, so the link is placed. A file at the link's path install did not place is
/// never replaced, forced or not (`place_link`).
pub(super) fn link_short_name(
    env: &InstallEnv,
    ours: &Path,
    force: bool,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<(), String> {
    let link = env.home.join(".local/bin").join(SHORT_NAME);
    let mut mine = vec![ours.to_path_buf()];
    if recorded_item(manifest, ItemKind::Link, &link).is_some() {
        mine.push(link.clone());
    }
    if !force {
        if let Some(owner) =
            env.path.as_deref().and_then(|path| find_short_name_owner(path, SHORT_NAME, &mine, &env.cwd))
        {
            let _ = writeln!(
                out,
                "skipped {}: {} is another program named {SHORT_NAME}; --short-name links anyway",
                link.display(),
                owner.display()
            );
            return Ok(());
        }
    }
    place_link(&link, ours, manifest, out)
}
