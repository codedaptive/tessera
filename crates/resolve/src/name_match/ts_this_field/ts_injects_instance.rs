//! `ts_injects_instance`: whether an injector a TS/JS class calls hands back an instance of what it is given.

use super::ts_declaration_head::ts_declaration_head;
use super::ts_injector::TsInjector;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_text::extract_import_mappings;
use ::shared::{Language, Node, NodeKind};
use regex::Regex;
use std::sync::LazyLock;

// Fork `name-matcher.ts:30405`: a declaration head returning `InstanceType<…>`. JavaScript's ASCII `\b` is
// `(?-u:\b)`. A compile error vouches for no declaration.
static INSTANCE_TYPE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)InstanceType\s*<"));

/// Whether `injector`, as `cls`'s file calls it, hands back an instance of the class it is given (fork
/// `tsInjectsInstance`, `name-matcher.ts:30396-30410`). `inject` when the file imports `inject` from `@angular/core`
/// (Vue's `inject(key)` returns whatever was provided under the key); `createInstance` when the project declares a
/// method or function of that name in the ES-module family (fork `ESM_FAMILY` :1921: TypeScript, TSX, JavaScript,
/// JSX, ArkTS) whose head (`ts_declaration_head`) returns an `InstanceType<…>`, as vscode's `IInstantiationService`
/// does. The fork's memo of the `createInstance` answer per context is not ported.
pub(super) fn ts_injects_instance(cls: &Node, injector: TsInjector, ctx: &dyn ResolutionContext) -> bool {
    match injector {
        TsInjector::Inject => ctx.read_file(&cls.file_path).is_some_and(|content| {
            extract_import_mappings(&cls.file_path, &content, cls.language)
                .iter()
                .any(|m| m.local_name == "inject" && m.source == "@angular/core")
        }),
        TsInjector::CreateInstance => ctx.get_nodes_by_name("createInstance").iter().any(|n| {
            matches!(n.kind, NodeKind::Method | NodeKind::Function)
                && matches!(
                    n.language,
                    Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Arkts
                )
                && ts_declaration_head(n, ctx)
                    .is_some_and(|head| INSTANCE_TYPE.as_ref().is_ok_and(|re| re.is_match(&head)))
        }),
    }
}
