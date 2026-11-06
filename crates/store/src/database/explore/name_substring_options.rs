//! `NameSubstringOptions`: the fork's name-substring LIKE scan options.

use ::shared::Language;
use ::shared::NodeKind;

/// Empty filter lists do not constrain the scan; kinds are ORed, languages are ORed, and both families are ANDed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameSubstringOptions {
    pub kinds: Vec<NodeKind>,
    pub languages: Vec<Language>,
    /// SQLite LIMIT: 0 returns nothing, any negative value means no limit. Defaults to 30.
    pub limit: i64,
    /// Also require `name NOT LIKE substring + '%'`; wildcard semantics are retained here too.
    pub exclude_prefix: bool,
}
