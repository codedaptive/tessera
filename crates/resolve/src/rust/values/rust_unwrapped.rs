//! `rust_unwrapped`: Result and Option unwraps retain the type's declaration site.

use crate::rust::scopes::split_rust_top_level;
use crate::rust::types::rust_path_head;
use crate::rust::types::RustWrittenType;

pub(crate) fn rust_unwrapped(
    mut written: RustWrittenType,
    times: usize,
) -> Option<RustWrittenType> {
    for _ in 0..times {
        let (_, name, args) = rust_path_head(&written.text)?;
        if !matches!(name.as_str(), "Result" | "Option") {
            return None;
        }
        written.text = split_rust_top_level(&args, b',').first()?.to_string();
    }
    Some(written)
}
