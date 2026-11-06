//! Keyed nested Lua tables extend a lexical receiver without changing sibling scope.

use super::{super::ExtractorContext, lua_static_field_name};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_lua_table_functions(&mut self, table: Node, receiver: &str) {
        stack_guard!();
        for field in table
            .named_children(&mut table.walk())
            .filter(|n| n.kind() == "field")
        {
            let (Some(name), Some(value)) = (
                field.child_by_field_name("name"),
                field.child_by_field_name("value"),
            ) else {
                continue;
            };
            let name = lua_static_field_name(
                name,
                self.source[field.byte_range()]
                    .trim_start()
                    .starts_with('['),
                self.source,
            );
            if name.is_empty() {
                continue;
            }
            match value.kind() {
                "function_definition" => {
                    self.extract_lua_function_value(value, name, Some(receiver), None)
                }
                "table_constructor" => {
                    self.extract_lua_table_functions(value, &format!("{receiver}.{name}"))
                }
                _ => {}
            }
        }
    }
}
