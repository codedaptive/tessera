//! `RustFields`: named or tuple declaration fields and the declaration's own parameters.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub(crate) struct RustFields {
    pub tuple: Vec<String>,
    pub named: HashMap<String, String>,
    pub generics: String,
}
