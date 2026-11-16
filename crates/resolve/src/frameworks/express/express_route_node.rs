//! One Express route node (fork 4fdda779 src/resolution/frameworks/express.ts:214-226,252-264).

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The route `method path` registered at 1-based `line`, spanning columns 0 to `end_column` (UTF-16 units). Its
/// qualified name is `{file}::{METHOD}:{path}`, unlike the shared `route_node`'s `{file}::route:{path}`.
pub(super) fn express_route_node(
    file: &str,
    line: u32,
    method: &str,
    path: &str,
    end_column: u32,
    language: Language,
) -> Node {
    let method = method.to_uppercase();
    Node {
        id: format!("route:{file}:{line}:{method}:{path}"),
        kind: NodeKind::Route,
        name: format!("{method} {path}"),
        qualified_name: format!("{file}::{method}:{path}"),
        file_path: file.to_string(),
        language,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
            .unwrap_or_default(),
    }
}
