//! `RefusalReason`: why a named-path sync did not take a path. Lead allowance (sync-sync-paths): no sibling test;
//! its wire shape is proven with `PathsSync`'s in `paths_sync_tests.rs`.

use serde::{Deserialize, Serialize};

/// Why a `syncPaths` request refused one of its paths: it is absolute, has any `..` component (even one that stays
/// inside), or leads out through a symlink or through a link that cannot be resolved (`outsideRoot`); discovery would
/// not keep it by its name (`notIndexable`); or the root's scope matcher ignores it (`ignored`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RefusalReason {
    OutsideRoot,
    NotIndexable,
    Ignored,
}
