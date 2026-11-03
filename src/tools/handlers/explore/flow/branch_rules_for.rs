//! Unsupported languages deliberately have no guards, rather than borrowing an unrelated grammar's rules.
use super::BranchRules;
pub(crate) fn branch_rules_for(language: &str) -> Option<BranchRules> {
    match language {
        "typescript" | "tsx" | "javascript" | "jsx" | "swift" | "python" | "java" => {
            super::branch_rules_web(language)
        }
        "kotlin" | "csharp" | "go" | "c" | "cpp" | "objc" => super::branch_rules_native(language),
        _ => None,
    }
}
