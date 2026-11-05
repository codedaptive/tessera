//! C and C++ type names become `references` from their owner, read at the name (tree-sitter.ts `pushCTypeRefs`
//! at 4fdda779).

use super::super::ExtractorContext;
use super::c_type_name::CTypeName;

impl ExtractorContext<'_> {
    pub(crate) fn push_c_type_refs(&mut self, types: Vec<CTypeName>, owner: &str) {
        for ty in types {
            self.emit_type_ref(&ty.name, ty.node, owner);
        }
    }
}
