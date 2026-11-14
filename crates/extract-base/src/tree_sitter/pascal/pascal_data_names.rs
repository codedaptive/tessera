//! The names a Pascal routine's class and unit give to data (the fork's pascalDataNames, tree-sitter.ts:10140-10164).

use super::super::ExtractorContext;
use super::strip_angle_groups;
use ::shared::NodeKind;
use std::collections::HashSet;

impl ExtractorContext<'_> {
    /// For a routine of class `class_qn` (`None` or empty: none), lowercased: every enum member's name (visible
    /// unqualified), the class's own fields, properties, constants and variables (qualified directly under it, generic
    /// arguments left out), and the unit's (no `::` in the qualified name). Built from the nodes so far at the first
    /// ask for the class and kept for the file.
    pub(crate) fn pascal_data_names(&mut self, class_qn: Option<&str>) -> &HashSet<String> {
        let class_qn = class_qn.filter(|qn| !qn.is_empty());
        let nodes = &self.result.nodes;
        self.pascal.data_name_sets.entry(class_qn.unwrap_or("").to_string()).or_insert_with(|| {
            let prefix = class_qn.map(|qn| format!("{}::", qn.to_lowercase()));
            let mut names = HashSet::new();
            for n in nodes {
                if n.kind == NodeKind::EnumMember {
                    names.insert(n.name.to_lowercase());
                    continue;
                }
                if !matches!(n.kind, NodeKind::Field | NodeKind::Property | NodeKind::Constant | NodeKind::Variable) {
                    continue;
                }
                let qn = strip_angle_groups(&n.qualified_name).to_lowercase();
                let own = prefix
                    .as_ref()
                    .is_some_and(|p| qn.strip_prefix(p.as_str()).is_some_and(|rest| !rest.contains("::")));
                if own || !qn.contains("::") {
                    names.insert(n.name.to_lowercase());
                }
            }
            names
        })
    }
}
