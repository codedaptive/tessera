//! `RustTypeRead`: receiver type and the wrappers lookup passes through.

use super::{RustTypeKind, RustWrittenType};

#[derive(Debug, Clone)]
pub(crate) struct RustTypeRead {
    pub kind: RustTypeKind,
    pub wrappers: Vec<String>,
    pub by_ref: bool,
    pub written: RustWrittenType,
}
