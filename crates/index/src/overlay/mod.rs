//! Overlays and their base: the changes an overlay must re-read or drop relative to its base revision
//! (`overlay_changes`), the overlay build over those changes (`build_overlay`), which marks itself under way
//! (`OVERLAY_BUILD_KEY`) until its rows are written, the finish of a build that stopped partway (`finish_overlay`),
//! whether a layer is current, marked or stale (`OverlayCurrency`, `overlay_currency_of`), the settled revision a
//! layer's base claims (`base_claim`), the writer's catch-up of a layer that builds, finishes or rebuilds it
//! (`catch_up_overlay`), the fold-in that brings the base up to a landed
//! revision (`fold_in`), and the base's sync that folds when it can and syncs the whole tree when it cannot
//! (`sync_base`).

mod base_claim;
mod build_overlay;
mod catch_up_overlay;
mod finish_overlay;
mod fold_in;
mod fold_in_key;
mod fold_plan;
mod fold_stamp;
mod fold_start;
mod overlay_build_key;
mod overlay_changes;
mod overlay_currency;
mod overlay_currency_of;
mod overlay_error;
mod sync_base;
mod sync_overlay;
pub use base_claim::base_claim;
pub use build_overlay::build_overlay;
pub use catch_up_overlay::catch_up_overlay;
pub use finish_overlay::finish_overlay;
pub use fold_in::fold_in;
pub use fold_in_key::FOLD_IN_KEY;
pub use overlay_build_key::OVERLAY_BUILD_KEY;
pub use overlay_changes::overlay_changes;
pub use overlay_currency::OverlayCurrency;
pub use overlay_currency_of::overlay_currency_of;
pub use overlay_error::OverlayError;
pub use sync_base::sync_base;

#[cfg(test)]
mod overlay_changes_tests;
