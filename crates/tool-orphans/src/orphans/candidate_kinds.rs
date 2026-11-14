//! `CANDIDATE_KINDS`: the node kinds orphans checks (fork orphans.ts `CANDIDATE_KINDS`).

/// Node kinds checked for orphans: declarations a caller names. Variables, constants, fields and properties are not
/// checked, because reads of them are under-edged in the index and most would be false orphans.
pub const CANDIDATE_KINDS: [&str; 11] = [
    "function",
    "method",
    "class",
    "struct",
    "interface",
    "trait",
    "protocol",
    "enum",
    "type_alias",
    "component",
    "union",
];
