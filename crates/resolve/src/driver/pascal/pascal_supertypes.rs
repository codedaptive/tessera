//! `pascal_supertypes`: the supertypes a Pascal class's head names.

use std::rc::Rc;
use std::sync::OnceLock;

use ::resolve_base::context::{file_lines, ResolutionContext};
use ::shared::Node;
use regex::Regex;

use super::PascalMemo;

/// How many lines from its first a class's head is read over (name-matcher.ts:23143).
const HEAD_LINES: usize = 3;

fn head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)=\s*class\s*(?:sealed|abstract)?\s*\(([^)]*)\)").expect("literal regex"))
}

fn name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[A-Za-z_][\w.:\\]*").expect("literal regex"))
}

/// The names in the parentheses of `= class(TBase, IFoo)` (`sealed` or `abstract` allowed before them), read over
/// the class's first three lines joined by spaces; each name's last part after `::`, `.` or `\`, without
/// `metaclass` and `object` (the fork's `declaredSupertypes` for Pascal, name-matcher.ts:23123-23147). Empty when the
/// head names none.
pub(super) fn pascal_supertypes(cls: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[String]> {
    let hit = memo.supertypes.borrow().get(&cls.id).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
    let start = usize::try_from(cls.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
    let head = lines.iter().skip(start).take(HEAD_LINES).map(String::as_str).collect::<Vec<_>>().join(" ");
    let supers: Rc<[String]> = head_re().captures(&head).map_or_else(Vec::new, |c| {
        name_re()
            .find_iter(&c[1])
            .map(|m| last_part(m.as_str()))
            .filter(|w| w != "metaclass" && w != "object")
            .collect()
    }).into();
    memo.supertypes.borrow_mut().insert(cls.id.clone(), Rc::clone(&supers));
    supers
}

/// The text after its last `::`, `.` or `\`.
fn last_part(name: &str) -> String {
    name.replace("::", ".").rsplit(['.', '\\']).next().unwrap_or_default().to_string()
}
