//! `objc_file_members`: what each Objective-C class one file declares has.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use super::objc_class_head::objc_class_head;
use super::objc_class_members::ObjcClassMembers;
use super::objc_head_line::objc_head_line;
use super::objc_member_ivars::objc_member_ivars;
use super::objc_member_property::objc_member_property;
use super::objc_synthesized::objc_synthesized;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;

/// Fork `/^\s*@end\b/` (name-matcher.ts:8536).
static END: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*@end(?-u:\b)").ok());
/// Fork `/^\s*@property\b/` (name-matcher.ts:8577).
static PROPERTY: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*@property(?-u:\b)").ok());

fn is(pattern: &LazyLock<Option<Regex>>, line: &str) -> bool {
    pattern.as_ref().is_some_and(|re| re.is_match(line))
}

/// Where a class declaration is (fork name-matcher.ts:8514-8518): its head until the first code after it, its ivar
/// block, or past both.
#[derive(Clone, Copy, PartialEq, Default)]
enum State {
    Head,
    Ivars,
    #[default]
    Body,
}

/// The fork's scan state (name-matcher.ts:8506-8522): the tables so far, the class being read and how.
#[derive(Default)]
struct Scan {
    tables: HashMap<String, ObjcClassMembers>,
    class: Option<String>,
    in_interface: bool,
    /// `Some("")` for a class extension `@interface Name ()`, `Some(name)` for a category.
    category: Option<String>,
    state: State,
    /// The head's unclosed `<` and `(`.
    open: i64,
    /// How many braces deep the ivar block is.
    depth: i64,
    /// A `@property` declaration read so far, until its `;`.
    property: Option<String>,
}

impl Scan {
    /// One line (fork name-matcher.ts:8524-8584), its `//` comment cut off.
    fn line(&mut self, raw: &str) {
        let mut line = raw.find("//").map_or(raw, |cut| &raw[..cut]);
        let head = objc_class_head(line);
        if let Some((end, interface, class, category)) = head.clone() {
            self.tables.entry(class.clone()).or_default();
            (self.class, self.in_interface, self.category) = (Some(class), interface, category);
            (self.state, self.open, self.property) = (State::Head, 0, None);
            line = &line[end..];
        } else if is(&END, line) {
            self.class = None;
            return;
        }
        if self.class.is_none() {
            return;
        }
        if self.state == State::Head {
            match objc_head_line(line, head.is_some(), &mut self.open) {
                None => return,
                Some(None) => self.state = State::Body,
                Some(Some(brace)) => {
                    (self.state, self.depth) = (State::Ivars, 0);
                    line = &line[brace..];
                }
            }
        }
        if self.state == State::Ivars {
            self.ivar_line(line);
        } else if !self.in_interface {
            if let Some(members) = self.members() {
                members.synthesized.extend(objc_synthesized(line));
            }
        } else {
            self.property_line(line);
        }
    }

    fn members(&mut self) -> Option<&mut ObjcClassMembers> {
        self.tables.get_mut(self.class.as_deref()?)
    }

    /// A line of the ivar block (fork name-matcher.ts:8558-8567): its ivars, between its braces, are the public
    /// ones only in a class's own `@interface`; the first declaration of a name stands.
    fn ivar_line(&mut self, line: &str) {
        self.depth += line
            .chars()
            .map(|c| match c {
                '{' => 1,
                '}' => -1,
                _ => 0,
            })
            .sum::<i64>();
        if self.depth <= 0 {
            self.state = State::Body;
        }
        let inner = line.find('{').map_or(line, |b| &line[b + 1..]);
        let inner = inner.find('}').map_or(inner, |b| &inner[..b]);
        let public = self.in_interface && self.category.is_none();
        let Some(members) = self.members() else {
            return;
        };
        let ivars = if public { &mut members.ivars } else { &mut members.own_ivars };
        for (name, class) in objc_member_ivars(inner) {
            ivars.entry(name).or_insert(class);
        }
    }

    /// An `@interface` body line (fork name-matcher.ts:8577-8584): a `@property` declaration is joined over its
    /// lines until a `;` or 400 UTF-16 units; the first declaration of a name stands.
    fn property_line(&mut self, line: &str) {
        if self.property.is_none() && !is(&PROPERTY, line) {
            return;
        }
        let joined = self.property.take().map_or_else(|| line.to_string(), |so_far| format!("{so_far} {line}"));
        if !joined.contains(';') && joined.encode_utf16().count() < 400 {
            self.property = Some(joined);
            return;
        }
        let in_category = self.category.as_deref().is_some_and(|c| !c.is_empty());
        if let (Some((name, class)), Some(members)) = (objc_member_property(&joined), self.members()) {
            members.properties.entry(name).or_insert((class, in_category));
        }
    }
}

/// What each Objective-C class `file_path` declares has, by class name (fork `objcFileMembers`,
/// name-matcher.ts:8493-8587): read from `@interface`s (a header's, a class extension's or a category's: the ivar
/// block right after the head, then `@property` declarations) and from an `@implementation`'s ivar block and
/// `@synthesize` lines, never a method body. An unreadable file declares nothing. The fork keeps each file's tables
/// in a per-context memo (`OBJC_MEMBER_TABLES`), a cache only: this reads the file on every call.
pub(crate) fn objc_file_members(file_path: &str, ctx: &dyn ResolutionContext) -> HashMap<String, ObjcClassMembers> {
    let mut scan = Scan::default();
    for raw in file_lines(ctx, file_path).unwrap_or_default() {
        scan.line(&raw);
    }
    scan.tables
}
