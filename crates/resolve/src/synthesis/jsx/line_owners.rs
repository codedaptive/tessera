//! `LineOwners`: which top-level value or file owns each line a tag sits on (#2587; 4fdda779
//! callback-synthesizer.ts:2650-2695).

use ::shared::Node;

/// Ownership is by line: a value owns the lines of its span no function or class holds and no other value or
/// statement shares; the file, the lines no node but itself, an import, an export or a route holds. So no tag
/// counts twice. `held` is 1 where a function or class holds a line and 2 where another node does; `values_on`
/// counts the values on a line, 2 meaning shared.
pub(super) struct LineOwners {
    pub(super) values: Vec<Node>,
    pub(super) file: Option<Node>,
    pub(super) held: Vec<u8>,
    pub(super) values_on: Vec<u8>,
}
