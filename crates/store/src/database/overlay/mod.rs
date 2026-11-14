//! `LayeredStore`: an overlay store file stacked over a base (a full index or another overlay), pinned to the base
//! content revision it was built over, and `OverlayBase`, the sealed trait of what it can be stacked over. Its
//! lifecycle (create, open, pin, clear), its change stamps, and the row ids it hands out.

mod base_pin;
mod clear_overlay;
mod create;
mod layered_index_layer;
mod layered_row_id;
mod layered_store;
mod now_millis;
mod open;
mod overlay_base;
mod pin_base;
mod require_current_pin;
mod store_overlay_base;
pub use layered_store::LayeredStore;
pub use overlay_base::OverlayBase;
#[cfg(test)]
mod base_pin_tests;
#[cfg(test)]
mod clear_overlay_tests;
#[cfg(test)]
mod create_tests;
#[cfg(test)]
mod layered_index_layer_tests;
#[cfg(test)]
mod layered_row_id_tests;
#[cfg(test)]
mod now_millis_tests;
#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod pin_base_tests;
#[cfg(test)]
mod require_current_pin_tests;
#[cfg(test)]
mod store_overlay_base_tests;
