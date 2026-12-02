//! `php_property_type`: the type of the PHP property a `$this->prop` receiver names.

use super::normalize_inferred_type_name::normalize_inferred_type_name;
use super::php_receiver_matcher::php_receiver_matcher;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use regex::Regex;

/// Lines over 10,000 UTF-16 units are skipped, as the fork's `line.length > 10_000` skips generated statements.
const MAX_LINE: usize = 10_000;

/// A type as PHP writes it, a namespace `\` allowed (`\w` ASCII, as JavaScript's).
const TYPED: &str = r"([A-Za-z_\\][A-Za-z0-9_\\]*)";

/// The normalized type of property `property` of the class around `r` (fork `inferLocalReceiverType` for a
/// `$this->prop` receiver, name-matcher.ts:23503-23521, :23713-23727). The property patterns
/// (`buildPhpPropertyTypePatterns`, :24281-24288) are a modifier-prefixed typed declaration (a typed property
/// `private ?Foo $prop;` or a promoted constructor parameter `private readonly Foo $prop`) and the assignment
/// `$this->prop = new Foo(...)`: a plain `$prop` local or parameter never aliases the property. The scan runs from the
/// call's line back to line one, then on to the end of the file, each line's patterns in order, the first capture
/// that normalizes winning. With none, the type of the variable assigned to it (`php_assigned_property_type`,
/// :24290-24349).
pub(crate) fn php_property_type(property: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
    let p = regex::escape(property);
    let b = r"(?-u:\b)";
    let patterns = [
        format!(r"{b}(?:(?:private|protected|public|readonly|static|final)(?:\(set\))?\s+)+\??{TYPED}\s+&?\${p}{b}"),
        format!(r"\$this->{p}{b}\s*=\s*new\s+{TYPED}"),
    ]
    .iter()
    .map(|s| cached_regex(s))
    .collect::<Option<Vec<_>>>()?;
    let lines = file_lines(ctx, &r.file_path)?;
    let call = usize::try_from(r.line.max(1)).ok()?.saturating_sub(1).min(lines.len().checked_sub(1)?);
    let declared = |line: &String| {
        if !scannable(line) {
            return None;
        }
        patterns
            .iter()
            .filter_map(|re| re.captures(line))
            .find_map(|c| normalize_inferred_type_name(&c[1]))
    };
    lines[..=call]
        .iter()
        .rev()
        .find_map(declared)
        .or_else(|| lines[call + 1..].iter().find_map(declared))
        .or_else(|| php_assigned_property_type(&p, &lines, call))
}

/// Whether a line is read at all: the fork skips an empty line (`!line`) and one over `MAX_LINE` units.
fn scannable(line: &str) -> bool {
    !line.is_empty() && line.encode_utf16().take(MAX_LINE + 1).count() <= MAX_LINE
}

/// The type of the variable a classic untyped property is assigned from (fork `inferPhpAssignedPropertyType`,
/// name-matcher.ts:24290-24349): the nearest `$this->prop = $var` at or above the call, else the first below it; then
/// `$var`'s type from the PHP local patterns (`php_receiver_matcher`), read from the assignment's line back up to the
/// first line holding the word `function` (that line itself read first), so another method's `$var` never types it.
fn php_assigned_property_type(escaped: &str, lines: &[String], call: usize) -> Option<String> {
    let assign = cached_regex(&format!(r"\$this->{escaped}(?-u:\b)\s*=\s*\$([A-Za-z0-9_]+)(?-u:\b)"))?;
    let assigned = |(at, line): (usize, &String)| assigned_variable(&assign, line).map(|var| (at, var));
    let (at, var) = lines[..=call]
        .iter()
        .enumerate()
        .rev()
        .find_map(assigned)
        .or_else(|| lines.iter().enumerate().skip(call + 1).find_map(assigned))?;
    let declares = php_receiver_matcher(&var)?;
    let function = cached_regex(r"(?-u:\b)function(?-u:\b)")?;
    for line in lines[..=at].iter().rev() {
        if scannable(line) {
            if let Some(found) = declares(line).iter().find_map(|raw| normalize_inferred_type_name(raw)) {
                return Some(found);
            }
        }
        if function.is_match(line) {
            return None;
        }
    }
    None
}

/// The variable `assign` captures on a line the fork reads (`scannable`).
fn assigned_variable(assign: &Regex, line: &str) -> Option<String> {
    if !scannable(line) {
        return None;
    }
    assign.captures(line).map(|c| c[1].to_string())
}
