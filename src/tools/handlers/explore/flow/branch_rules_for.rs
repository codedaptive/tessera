//! Unsupported languages deliberately have no guards, rather than borrowing an unrelated grammar's rules.
use super::BranchRules;
pub(crate) fn branch_rules_for(language: &str) -> Option<BranchRules> {
    let (boundaries, inline, bindings, blocks): (&[_], &[_], &[_], &[_]) = match language {
        "typescript" | "tsx" | "javascript" | "jsx" => (
            &["function_declaration", "method_definition", "generator_function_declaration", "class_declaration", "class_body", "class", "program"],
            &["arrow_function", "function_expression", "function", "generator_function"],
            &["variable_declarator", "assignment_expression", "export_statement", "public_field_definition", "field_definition", "lexical_declaration"],
            &["statement_block", "program", "switch_case", "switch_default"]),
        "swift" => (
            &["function_declaration", "init_declaration", "deinit_declaration", "class_declaration", "protocol_declaration", "computed_property", "source_file"],
            &["lambda_literal"], &["property_declaration", "assignment"], &["statements", "function_body"]),
        "python" => (
            &["function_definition", "class_definition", "module"], &["lambda"],
            &["assignment", "augmented_assignment"], &["block", "module"]),
        "java" => (
            &["method_declaration", "constructor_declaration", "class_declaration", "class_body", "interface_declaration", "enum_declaration", "record_declaration", "program"],
            &["lambda_expression"], &["variable_declarator", "assignment_expression", "field_declaration"],
            &["block", "switch_block_statement_group", "program", "constructor_body"]),
        "kotlin" => (
            &["function_declaration", "secondary_constructor", "class_declaration", "class_body", "object_declaration", "getter", "setter", "source_file"],
            &["lambda_literal", "anonymous_function"], &["property_declaration", "assignment"],
            &["statements", "function_body", "source_file"]),
        "csharp" => (
            &["method_declaration", "constructor_declaration", "local_function_statement", "class_declaration", "struct_declaration", "record_declaration", "interface_declaration", "declaration_list", "property_declaration", "accessor_declaration", "compilation_unit"],
            &["lambda_expression", "anonymous_method_expression"], &["variable_declarator", "assignment_expression", "equals_value_clause"],
            &["block", "switch_section", "compilation_unit"]),
        "go" => (
            &["function_declaration", "method_declaration", "source_file"], &["func_literal"],
            &["short_var_declaration", "var_spec", "assignment_statement", "const_spec"],
            &["block", "expression_case", "default_case", "type_case", "communication_case", "source_file"]),
        "c" | "cpp" | "objc" => (
            &["function_definition", "class_specifier", "struct_specifier", "namespace_definition", "translation_unit", "field_declaration_list"],
            &["lambda_expression"], &["init_declarator", "assignment_expression"],
            &["compound_statement", "case_statement", "translation_unit"]),
        _ => return None,
    };
    Some(BranchRules { boundaries, inline, bindings, blocks })
}
