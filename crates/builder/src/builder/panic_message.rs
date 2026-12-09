//! `panic_message`: the text a caught panic carried.

use std::any::Any;

/// The `&str` or `String` a panic carried (what `panic!` with a message gives), else a fixed text.
pub(super) fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic with no message".to_string())
}
