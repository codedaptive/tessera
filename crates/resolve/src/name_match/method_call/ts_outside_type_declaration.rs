//! `ts_outside_type_declaration`: the project file declaring a package's module, for a type imported from it.

use crate::import_scope::is_out_of_repo_import;
use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_text::extract_import_mappings;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::UnresolvedRef;

/// For a type written as `written` (simple name `type_name`) whose first identifier the call's file imports from a
/// package outside the project (fork `tsOutsideTypeDeclaration`, name-matcher.ts:30952-30980): the file of the first
/// node named `type_name` in the reference's language family whose text declares that package's module (`declare
/// module 'pkg'` or `"pkg"`, a `node:` import being its bare module's), as `Some(Some(file))`; `Some(None)` when no
/// such file exists, so the type has no project method. `None` when the type is not imported from outside the
/// project: no binding, or one `is_out_of_repo_import` does not call a declared package's.
pub(crate) fn ts_outside_type_declaration(
    written: &str,
    type_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<String>> {
    let written = written.trim();
    let head = &written[..written
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(written.len())];
    if head.is_empty() || head.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let content = ctx.read_file(&r.file_path)?;
    let mappings = extract_import_mappings(&r.file_path, &content, r.language);
    let binding = mappings.iter().find(|m| m.local_name == head)?;
    let cfg = ProjectConfig::default();
    if !is_out_of_repo_import(ctx, &cfg, &binding.source, &r.file_path, r.language) {
        return None;
    }
    // The fork's `(['"])…\1` backreference, which Rust's regex lacks, as one alternative per quote kind.
    let pkg = ::regex::escape(binding.source.strip_prefix("node:").unwrap_or(&binding.source));
    let declares = Regex::new(&format!(
        r#"(?-u:\b)declare\s+module\s+(?:'(?:node:)?{pkg}'|"(?:node:)?{pkg}")"#
    ))
    .ok()?;
    Some(
        ctx.get_nodes_by_name(type_name)
            .into_iter()
            .filter(|n| same_language_family(n.language, r.language))
            .find(|n| ctx.read_file(&n.file_path).is_some_and(|text| declares.is_match(&text)))
            .map(|n| n.file_path),
    )
}
