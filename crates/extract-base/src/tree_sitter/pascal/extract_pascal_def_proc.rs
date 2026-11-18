//! A Pascal routine's implementation, walked as its declaration's body (tree-sitter.ts:9235-9324).

use super::super::ExtractorContext;
use super::{pascal_named_child, strip_angle_groups, truncate_at_angle};
use crate::is_js_whitespace;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The implementation's calls belong to the routine it implements: the method or function whose dotted name or
    /// bare name matches (case-insensitive), else, for a free routine (no `.` in its name) that nothing declares, a
    /// function node made from its header, else the current scope. A method's class (`TList<T>.Add` belongs to
    /// `TList`) rides along for the names its body reads.
    pub(crate) fn extract_pascal_def_proc(&mut self, node: Node) {
        let Some(header) = pascal_named_child(node, "declProc") else {
            return;
        };
        let Some(name) = header.child_by_field_name("name") else {
            return;
        };
        let full_name = self.walk_source().node_text(name).trim_matches(is_js_whitespace).to_string();
        let short_name = full_name.rsplit('.').next().unwrap_or(&full_name);
        let full_key = full_name.to_lowercase();
        let short_key = short_name.to_lowercase();
        let index = self.pascal_method_index();
        let mut routine_id = index.get(&full_key).or_else(|| index.get(&short_key)).cloned();
        let dotted = full_name.contains('.');
        if routine_id.is_none() && !dotted {
            routine_id = self.extract_pascal_free_routine(header, &full_name, full_key, short_key.clone());
        }
        let Some(routine_id) = routine_id.or_else(|| self.node_stack.last().cloned()) else {
            return;
        };
        let written = strip_angle_groups(&full_name);
        let owner = dotted.then(|| written.rsplit_once('.').map_or("", |(owner, _)| owner).replace('.', "::"));
        let id = routine_id.clone();
        // What a routine nested in this one is qualified under: the routine's node, or its name as written when
        // the implementation matched none.
        let qualified_name = move |ctx: &ExtractorContext| match ctx.result.nodes.iter().find(|n| n.id == id) {
            Some(routine) if routine.kind != NodeKind::File => routine.qualified_name.clone(),
            _ => written.replace('.', "::"),
        };
        let routine = truncate_at_angle(&short_key).to_string();
        self.walk_pascal_routine(node, routine_id, owner, routine, &qualified_name);
    }
}
