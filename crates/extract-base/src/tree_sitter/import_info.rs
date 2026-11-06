//! The common import hook result; `handled_refs` suppresses the common module reference when the hook owns it.

pub struct ImportInfo {
    pub module_name: String,
    pub signature: String,
    pub handled_refs: bool,
}
