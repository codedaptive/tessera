//! `alias_may_name`: the fork's `aliasMayName` (4fdda779 const-alias-synthesizer.ts:242-254, with
//! `MAX_NAMES_LOOKED_UP` :61-62 and `ALIAS_KINDS` / `ALIAS_LANGUAGES` :40-41).

use super::aliased_paths::aliased_paths;
use super::is_fn_kind::is_fn_kind;
use super::is_value::is_value;
use crate::synthesis::jsx::is_js_family;
use ::shared::{Language, Node, NodeKind};
use ::store::{StoreError, TopLevelSignatureReads};

/// Changed definitions a sync looks each alias up by. Past this it has changed enough to redraw them all (fork :61).
const MAX_NAMES_LOOKED_UP: usize = 64;

/// Whether a module-level value in the project names one of the definitions a sync just changed. `const late =
/// fns.join` gets its edge from a sync that adds `join` to `fns.ts`: that file has nothing else to mark it as read
/// by a pass, and the alias's own file is not among those the sync touches. Only TypeScript, JavaScript, TSX and
/// JSX functions, methods, components, constants and variables count; none of them is `false`, more than 64 distinct
/// names is `true` without a lookup, and otherwise it is `true` when a constant or variable's `= …` signature hands
/// on a path whose last segment is one of the names. A store error is returned, never read as an answer.
pub fn alias_may_name(reads: &dyn TopLevelSignatureReads, defined: &[Node]) -> Result<bool, StoreError> {
    let mut names: Vec<&str> = Vec::new();
    for n in defined {
        if is_js_family(n.language) && (is_fn_kind(n) || is_value(n)) && !names.contains(&n.name.as_str()) {
            names.push(&n.name);
        }
    }
    if names.is_empty() {
        return Ok(false);
    }
    if names.len() > MAX_NAMES_LOOKED_UP {
        return Ok(true);
    }
    let signatures = reads.top_level_signatures_mentioning(
        &[NodeKind::Constant, NodeKind::Variable],
        &[Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx],
        &names,
    )?;
    Ok(signatures.iter().any(|signature| {
        signature.strip_prefix("= ").is_some_and(|rest| {
            aliased_paths(rest)
                .iter()
                .any(|path| names.contains(&path.rsplit('.').next().unwrap_or_default()))
        })
    }))
}
