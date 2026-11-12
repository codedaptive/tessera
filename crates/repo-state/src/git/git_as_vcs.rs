//! `GitAsVcs`: an old `&dyn Git` seen as a `Vcs`, for the entry points that still take one.

use super::Git;

/// Answers, through a `Git`, only what the old `&dyn Git` entry points ask: `classify_nested_repository`
/// (`working_copy_root`, `shared_store`) and the index hook wrappers (`hooks_dir`). Every other `Vcs` question is
/// Unavailable without calling git. It stands until r24-vcs-sync-remove deletes those entry points (S-102).
pub struct GitAsVcs<'a>(pub &'a dyn Git);
