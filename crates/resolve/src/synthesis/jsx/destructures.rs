//! `destructures`: whether code binds a name in a destructuring pattern before an offset (4fdda779
//! callback-synthesizer.ts:2373-2390).

use super::binding_element_at::binding_element_at;
use super::code_scan::pos;

/// Whether `src`, before byte `end`, binds `name` in a destructuring pattern: a declaration's (`const { Sidebar,
/// Footer } = excalidrawLib`, `const [Panel] = useState(…)`) or a parameter's (`({ children, Header }) =>`, `({
/// icon: Icon }) =>`), nested patterns included. A renamed key binds nothing (`{ footer: Footer }` binds
/// `Footer`), nor does a default value or a type literal after the pattern, and a declaration of `require(…)` or
/// `import(…)` binds the module's own export. `src` is code (`jsx_code`), so a bracket in a string is blank.
pub(super) fn destructures(src: &str, name: &str, end: usize) -> bool {
    occurrences(src, name, 0, end).any(|at| binding_element_at(src, pos(at), pos(name.len())))
}

/// The byte offsets of `name` in `src` from `from` up to (not at or past) `end`, each search starting past the
/// last match, as the fork's `indexOf` loops step.
pub(super) fn occurrences<'s>(
    src: &'s str,
    name: &'s str,
    from: usize,
    end: usize,
) -> impl Iterator<Item = usize> + 's {
    let mut next = Some(from);
    std::iter::from_fn(move || {
        let start = next?;
        let at = start + src.get(start..)?.find(name)?;
        next = Some(at + name.len().max(1));
        Some(at)
    })
    .take_while(move |&at| at < end)
}
