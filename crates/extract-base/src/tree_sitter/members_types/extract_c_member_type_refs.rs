//! A C, C++ or Objective-C class, struct or union references its members' declared types from the container, so
//! impact can reach it even when a member has no node (tree-sitter.ts `extractCMemberTypeRefs` at 4fdda779).

use super::super::ExtractorContext;
use super::c_member_type_names::c_member_type_names;
use super::is_unnamed_member_type::is_unnamed_member_type;
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `owner_index` is the class node in `result.nodes`; its name is what the members' own-name check skips.
    pub(crate) fn extract_c_member_type_refs(&mut self, specifier: Node, owner_index: usize) {
        if !matches!(self.extractor.language(), Language::C | Language::Cpp | Language::Objc)
            || is_unnamed_member_type(specifier)
        {
            return;
        }
        let owner = &self.result.nodes[owner_index];
        let (name, id) = (owner.name.clone(), owner.id.clone());
        let types = c_member_type_names(specifier, &name, &self.walk_source());
        self.push_c_type_refs(types, &id);
    }
}
